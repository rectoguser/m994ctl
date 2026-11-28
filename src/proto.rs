pub const REPORT_ID_CMD: u8 = 0x08;
pub const REPORT_ID_REPLY: u8 = 0x09;

pub fn checksum(bytes: &[u8]) -> u8 {
    let sum = bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    0x55u8.wrapping_sub(sum)
}

pub fn build_feature_packet(payload: &[u8]) -> [u8; 17] {
    let mut buf = [0u8; 17];
    buf[0] = REPORT_ID_CMD;
    let len = payload.len().min(15);
    buf[1..1 + len].copy_from_slice(&payload[..len]);
    buf[16] = checksum(&buf[..16]);
    buf
}

pub fn verify_reply(reply: &[u8; 17], expected_cmd: u8) -> Result<(), String> {
    if reply[0] != REPORT_ID_REPLY {
        return Err(format!("unexpected report id: 0x{:02x}", reply[0]));
    }
    if reply[16] != checksum(&reply[..16]) {
        return Err(format!(
            "bad checksum: got 0x{:02x}, expected 0x{:02x}",
            reply[16],
            checksum(&reply[..16])
        ));
    }
    if reply[1] != expected_cmd {
        return Err(format!(
            "unexpected cmd echo: 0x{:02x} (expected 0x{:02x})",
            reply[1], expected_cmd
        ));
    }
    if reply[2] != 0 {
        return Err(format!("device returned error status: 0x{:02x}", reply[2]));
    }
    Ok(())
}

pub fn decode_polling_rate(code: u8) -> Option<u16> {
    match code {
        1 => Some(1000),
        2 => Some(500),
        4 => Some(250),
        8 => Some(125),
        _ => None,
    }
}

pub fn encode_polling_rate(hz: u16) -> Option<u8> {
    match hz {
        1000 => Some(1),
        500 => Some(2),
        250 => Some(4),
        125 => Some(8),
        _ => None,
    }
}

pub fn decode_dpi_3395(chunk: &[u8]) -> (u32, u32) {
    let x_hw = chunk[0] as u32 | (((chunk[2] & 0x0C) as u32) << 6);
    let y_hw = chunk[1] as u32 | (((chunk[2] & 0xC0) as u32) << 2);
    ((x_hw + 1) * 50, (y_hw + 1) * 50)
}

pub fn encode_dpi_3395(dpi_x: u32, dpi_y: u32) -> Result<[u8; 4], String> {
    if !(50..=26000).contains(&dpi_x) || !(50..=26000).contains(&dpi_y) {
        return Err("DPI должен быть в диапазоне 50..=26000".into());
    }
    let x_hw = (dpi_x / 50).saturating_sub(1);
    let y_hw = (dpi_y / 50).saturating_sub(1);
    let b0 = (x_hw & 0xFF) as u8;
    let b1 = (y_hw & 0xFF) as u8;
    let b2 = ((((x_hw >> 8) & 0x03) << 2) | (((y_hw >> 8) & 0x03) << 6)) as u8;
    let b3 = checksum(&[b0, b1, b2]);
    Ok([b0, b1, b2, b3])
}

pub fn encode_pair(val: u8) -> [u8; 2] {
    [val, checksum(&[val])]
}