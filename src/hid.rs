use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;

use crate::proto::{build_feature_packet, verify_reply};

const HIDIOCSFEATURE_17: libc::c_ulong =
    (3 << 30) | (17 << 16) | (('H' as libc::c_ulong) << 8) | 0x06;

pub struct MouseDevice {
    file: File,
    pub path: PathBuf,
    pub log: Vec<String>,
    unlocked: bool,
}

impl MouseDevice {
    pub fn open() -> io::Result<Self> {
        let mut entries: Vec<_> = fs::read_dir("/sys/class/hidraw")?
            .filter_map(|e| e.ok())
            .collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let sys_path = entry.path();
            let Ok(uevent) = fs::read_to_string(sys_path.join("device/uevent")) else {
                continue;
            };
            if !uevent.contains("000025A7") {
                continue;
            }
            let Ok(desc) = fs::read(sys_path.join("device/report_descriptor")) else {
                continue;
            };
            if desc.windows(2).any(|w| w == [0x85, 0x08]) {
                let dev_path = PathBuf::from("/dev").join(entry.file_name());
                let file = OpenOptions::new().read(true).write(true).open(&dev_path)?;
                return Ok(Self {
                    file,
                    path: dev_path,
                    log: Vec::new(),
                    unlocked: false,
                });
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Мышь Areson 25A7 (hidraw с Report ID 0x08) не найдена",
        ))
    }

    pub fn send_cmd(&mut self, payload: &[u8], expected_cmd: u8) -> Result<[u8; 17], String> {
        let mut pkt = build_feature_packet(payload);
        let fd = self.file.as_raw_fd();

        self.log.push(format!(
            "TX: {}",
            pkt.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
        ));

        let ret = unsafe { libc::ioctl(fd, HIDIOCSFEATURE_17, pkt.as_mut_ptr()) };
        if ret < 0 {
            return Err(format!("HIDIOCSFEATURE failed: {}", io::Error::last_os_error()));
        }

        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, 500) };
        if ready < 0 {
            return Err(format!("poll failed: {}", io::Error::last_os_error()));
        }
        if ready == 0 {
            return Err("timeout waiting for reply".to_string());
        }

        let mut reply = [0u8; 17];
        let n = self.file.read(&mut reply).map_err(|e| e.to_string())?;
        if n < 17 {
            return Err(format!("short read: {n} bytes"));
        }

        self.log.push(format!(
            "RX: {}",
            reply.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
        ));

        verify_reply(&reply, expected_cmd)?;
        Ok(reply)
    }

    pub fn unlock(&mut self) -> Result<(), String> {
        self.send_cmd(&[0x01, 0x00, 0x00, 0x00, 0x08, 0x01, 0x02, 0x03, 0x04], 0x01)?;
        self.unlocked = true;
        Ok(())
    }

    pub fn commit_settings(&mut self) {
        let _ = self.send_cmd(&[0x09], 0x09);
    }

    pub fn get_connect_status(&mut self) -> Result<bool, String> {
        let rep = self.send_cmd(&[0x03], 0x03)?;
        Ok(rep[6] != 0)
    }

    pub fn get_battery(&mut self) -> Result<(u8, bool), String> {
        let rep = self.send_cmd(&[0x04], 0x04)?;
        Ok((rep[6], rep[7] != 0))
    }

    pub fn read_eeprom(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len);
        let mut offset = 0usize;
        while offset < len {
            let chunk = (len - offset).min(10) as u8;
            let cur = addr + offset as u16;
            let rep = self.send_cmd(
                &[0x08, 0x00, (cur >> 8) as u8, (cur & 0xff) as u8, chunk],
                0x08,
            )?;
            out.extend_from_slice(&rep[6..6 + chunk as usize]);
            offset += chunk as usize;
        }
        Ok(out)
    }

    pub fn write_eeprom(&mut self, addr: u16, data: &[u8]) -> Result<(), String> {
        if !self.unlocked {
            self.unlock()?;
        }
        let mut offset = 0usize;
        while offset < data.len() {
            let chunk = (data.len() - offset).min(10);
            let cur = addr + offset as u16;
            let mut payload = [0u8; 15];
            payload[0] = 0x07;
            payload[2] = (cur >> 8) as u8;
            payload[3] = (cur & 0xff) as u8;
            payload[4] = chunk as u8;
            payload[5..5 + chunk].copy_from_slice(&data[offset..offset + chunk]);
            self.send_cmd(&payload, 0x07)?;
            offset += chunk;
        }
        Ok(())
    }
}