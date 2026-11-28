use eframe::egui;
use m994ctl::config::*;
use m994ctl::hid::MouseDevice;
use m994ctl::proto::{
    checksum, decode_dpi_3395, decode_polling_rate, encode_dpi_3395, encode_pair,
    encode_polling_rate,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const LOGO_BYTES: &[u8] = include_bytes!("../../assets/logo.png");

#[derive(Clone, Copy, PartialEq)]
enum UiTheme {
    RedragonDark,
    MidnightCyan,
    Emerald,
    Violet,
    Light,
}

impl UiTheme {
    fn all() -> [UiTheme; 5] {
        [
            UiTheme::RedragonDark,
            UiTheme::MidnightCyan,
            UiTheme::Emerald,
            UiTheme::Violet,
            UiTheme::Light,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            UiTheme::RedragonDark => "Redragon Dark",
            UiTheme::MidnightCyan => "Midnight Cyan",
            UiTheme::Emerald => "Emerald Matrix",
            UiTheme::Violet => "Violet Cyber",
            UiTheme::Light => "Light Clean",
        }
    }

    fn id(self) -> &'static str {
        match self {
            UiTheme::RedragonDark => "redragon",
            UiTheme::MidnightCyan => "cyan",
            UiTheme::Emerald => "emerald",
            UiTheme::Violet => "violet",
            UiTheme::Light => "light",
        }
    }

    fn from_id(s: &str) -> Self {
        match s.trim() {
            "cyan" => UiTheme::MidnightCyan,
            "emerald" => UiTheme::Emerald,
            "violet" => UiTheme::Violet,
            "light" => UiTheme::Light,
            _ => UiTheme::RedragonDark,
        }
    }

    fn colors(self) -> ThemeColors {
        match self {
            UiTheme::RedragonDark => ThemeColors {
                dark: true,
                bg_main: egui::Color32::from_rgb(18, 18, 22),
                bg_sidebar: egui::Color32::from_rgb(24, 24, 30),
                bg_card: egui::Color32::from_rgb(31, 31, 38),
                border: egui::Color32::from_rgb(50, 50, 62),
                widget_bg: egui::Color32::from_rgb(44, 44, 54),
                widget_hover: egui::Color32::from_rgb(64, 64, 78),
                accent: egui::Color32::from_rgb(218, 34, 46),
                accent_text: egui::Color32::WHITE,
                status_text: egui::Color32::from_rgb(90, 200, 250),
                muted: egui::Color32::from_rgb(155, 155, 170),
            },
            UiTheme::MidnightCyan => ThemeColors {
                dark: true,
                bg_main: egui::Color32::from_rgb(13, 19, 28),
                bg_sidebar: egui::Color32::from_rgb(17, 25, 38),
                bg_card: egui::Color32::from_rgb(23, 33, 49),
                border: egui::Color32::from_rgb(40, 58, 84),
                widget_bg: egui::Color32::from_rgb(34, 48, 70),
                widget_hover: egui::Color32::from_rgb(48, 68, 98),
                accent: egui::Color32::from_rgb(2, 132, 199),
                accent_text: egui::Color32::WHITE,
                status_text: egui::Color32::from_rgb(56, 189, 248),
                muted: egui::Color32::from_rgb(148, 163, 184),
            },
            UiTheme::Emerald => ThemeColors {
                dark: true,
                bg_main: egui::Color32::from_rgb(16, 20, 19),
                bg_sidebar: egui::Color32::from_rgb(21, 27, 25),
                bg_card: egui::Color32::from_rgb(28, 36, 33),
                border: egui::Color32::from_rgb(46, 62, 56),
                widget_bg: egui::Color32::from_rgb(39, 50, 46),
                widget_hover: egui::Color32::from_rgb(54, 70, 64),
                accent: egui::Color32::from_rgb(16, 155, 108),
                accent_text: egui::Color32::WHITE,
                status_text: egui::Color32::from_rgb(52, 211, 153),
                muted: egui::Color32::from_rgb(156, 175, 168),
            },
            UiTheme::Violet => ThemeColors {
                dark: true,
                bg_main: egui::Color32::from_rgb(18, 16, 26),
                bg_sidebar: egui::Color32::from_rgb(24, 21, 35),
                bg_card: egui::Color32::from_rgb(32, 28, 46),
                border: egui::Color32::from_rgb(56, 48, 80),
                widget_bg: egui::Color32::from_rgb(46, 40, 66),
                widget_hover: egui::Color32::from_rgb(64, 56, 92),
                accent: egui::Color32::from_rgb(124, 58, 237),
                accent_text: egui::Color32::WHITE,
                status_text: egui::Color32::from_rgb(167, 139, 250),
                muted: egui::Color32::from_rgb(168, 162, 190),
            },
            UiTheme::Light => ThemeColors {
                dark: false,
                bg_main: egui::Color32::from_rgb(241, 243, 247),
                bg_sidebar: egui::Color32::from_rgb(230, 233, 240),
                bg_card: egui::Color32::WHITE,
                border: egui::Color32::from_rgb(206, 212, 222),
                widget_bg: egui::Color32::from_rgb(225, 229, 237),
                widget_hover: egui::Color32::from_rgb(208, 214, 226),
                accent: egui::Color32::from_rgb(210, 32, 44),
                accent_text: egui::Color32::WHITE,
                status_text: egui::Color32::from_rgb(2, 110, 170),
                muted: egui::Color32::from_rgb(100, 108, 122),
            },
        }
    }
}

#[derive(Clone, Copy)]
struct ThemeColors {
    dark: bool,
    bg_main: egui::Color32,
    bg_sidebar: egui::Color32,
    bg_card: egui::Color32,
    border: egui::Color32,
    widget_bg: egui::Color32,
    widget_hover: egui::Color32,
    accent: egui::Color32,
    accent_text: egui::Color32,
    status_text: egui::Color32,
    muted: egui::Color32,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    DpiSensor,
    Lighting,
    Buttons,
    Macros,
    Profiles,
    SystemLog,
}

#[derive(Clone, Copy, PartialEq)]
enum SwEffect {
    None,
    Rainbow,
    DualColor,
    Battery,
}

struct M994App {
    tab: Tab,
    theme: UiTheme,
    theme_applied: Option<UiTheme>,
    logo_tex: Option<egui::TextureHandle>,
    cfg: Option<MouseConfig>,
    saved: Option<MouseConfig>,
    battery: Option<(u8, bool)>,
    connected: bool,
    status_msg: String,
    debug_logs: Vec<String>,
    sw_effect: SwEffect,
    sw_interval_ms: u64,
    sw_last_tick: Instant,
    sw_hue: f32,
    sw_dual_a: [u8; 3],
    sw_dual_b: [u8; 3],
    sw_dual_toggle: bool,
    fire_slot: usize,
    fire_btn: u8,
    fire_delay_ms: u16,
    fire_while_held: bool,
    fire_repeat: u8,
    test_slot: usize,
    macro_slot: usize,
    macro_name: String,
    macro_loop_mode: u8,
    macro_loop_count: u8,
    macro_steps: Vec<MacroStep>,
    new_key_idx: usize,
    new_delay_ms: u16,
    profile_name: String,
    profile_list: Vec<String>,
    confirm_reset: bool,
    fix_25ms_active: bool,
    udev_active: bool,
}

impl M994App {
    fn new() -> Self {
        let saved_theme = fs::read_to_string(Self::theme_file())
            .map(|s| UiTheme::from_id(&s))
            .unwrap_or(UiTheme::RedragonDark);

        let mut app = Self {
            tab: Tab::DpiSensor,
            theme: saved_theme,
            theme_applied: None,
            logo_tex: None,
            cfg: None,
            saved: None,
            battery: None,
            connected: false,
            status_msg: String::new(),
            debug_logs: Vec::new(),
            sw_effect: SwEffect::None,
            sw_interval_ms: 1500,
            sw_last_tick: Instant::now(),
            sw_hue: 0.0,
            sw_dual_a: [255, 0, 80],
            sw_dual_b: [0, 180, 255],
            sw_dual_toggle: false,
            fire_slot: 4,
            fire_btn: 0x01,
            fire_delay_ms: 8,
            fire_while_held: true,
            fire_repeat: 3,
            test_slot: 4,
            macro_slot: 4,
            macro_name: "MyMacro".into(),
            macro_loop_mode: 0xFE,
            macro_loop_count: 1,
            macro_steps: vec![
                MacroStep { is_mouse: false, code: 0x04, down: true, delay_ms: 20 },
                MacroStep { is_mouse: false, code: 0x04, down: false, delay_ms: 20 },
            ],
            new_key_idx: 0,
            new_delay_ms: 20,
            profile_name: "gaming".into(),
            profile_list: Vec::new(),
            confirm_reset: false,
            fix_25ms_active: false,
            udev_active: false,
        };
        app.check_system_fixes();
        app.refresh_profiles();
        app.reload();
        app
    }

    fn config_dir() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".config/m994ctl")
    }

    fn theme_file() -> PathBuf {
        Self::config_dir().join("theme.txt")
    }

    fn save_theme(&self) {
        let dir = Self::config_dir();
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(Self::theme_file(), self.theme.id());
    }

    fn check_system_fixes(&mut self) {
        self.fix_25ms_active = fs::read_to_string("/etc/libinput/local-overrides.quirks")
            .map(|s| s.contains("ModelBouncingKeys=1"))
            .unwrap_or(false);
        self.udev_active = Path::new("/etc/udev/rules.d/99-m994.rules").exists();
    }

    fn toggle_25ms_fix(&mut self, enable: bool) {
        let cmd = if enable {
            "mkdir -p /etc/libinput && printf '[Disable Mouse Debounce]\\nMatchUdevType=mouse\\nModelBouncingKeys=1\\n' > /etc/libinput/local-overrides.quirks"
        } else {
            "rm -f /etc/libinput/local-overrides.quirks"
        };
        match Command::new("pkexec").args(["sh", "-c", cmd]).status() {
            Ok(st) if st.success() => {
                self.check_system_fixes();
                self.status_msg = if enable {
                    "Фикс 25 мс включён! Перезайдите в Hyprland.".into()
                } else {
                    "Фикс 25 мс отключён. Перезайдите в Hyprland.".into()
                };
            }
            Ok(_) => self.status_msg = "Отменено или нет прав pkexec.".into(),
            Err(e) => self.status_msg = format!("Ошибка запуска pkexec: {e}"),
        }
    }

    fn install_udev_rule(&mut self) {
        let script = r#"printf 'SUBSYSTEM=="hidraw", ATTRS{idVendor}=="25a7", ATTRS{idProduct}=="fa7b", MODE="0660", GROUP="wheel", TAG+="uaccess"\nSUBSYSTEM=="hidraw", ATTRS{idVendor}=="25a7", ATTRS{idProduct}=="fa7c", MODE="0660", GROUP="wheel", TAG+="uaccess"\n' > /etc/udev/rules.d/99-m994.rules && udevadm control --reload-rules && udevadm trigger --action=add --subsystem-match=hidraw"#;
        match Command::new("pkexec").args(["sh", "-c", script]).status() {
            Ok(st) if st.success() => {
                self.check_system_fixes();
                self.reload();
                self.status_msg = "Правила udev установлены!".into();
            }
            Ok(_) => self.status_msg = "Установка udev отменена.".into(),
            Err(e) => self.status_msg = format!("Ошибка pkexec: {e}"),
        }
    }

    fn profiles_dir() -> PathBuf {
        Self::config_dir().join("profiles")
    }

    fn refresh_profiles(&mut self) {
        let dir = Self::profiles_dir();
        let _ = fs::create_dir_all(&dir);
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                if let Some(name) = e.path().file_stem().and_then(|s| s.to_str()) {
                    if e.path().extension().and_then(|s| s.to_str()) == Some("cfg") {
                        names.push(name.to_string());
                    }
                }
            }
        }
        names.sort();
        self.profile_list = names;
    }

    fn push_logs(&mut self, logs: Vec<String>) {
        self.debug_logs.extend(logs);
        if self.debug_logs.len() > 200 {
            let drain = self.debug_logs.len() - 200;
            self.debug_logs.drain(..drain);
        }
    }

    fn reload(&mut self) {
        let mut dev = match MouseDevice::open() {
            Ok(d) => d,
            Err(e) => {
                self.status_msg = format!("Устройство не найдено: {e}");
                self.cfg = None;
                return;
            }
        };
        self.connected = dev.get_connect_status().unwrap_or(false);
        self.battery = dev.get_battery().ok();

        match dev.read_eeprom(0x0000, 0xB5) {
            Ok(rom) => {
                let mut stages = Vec::with_capacity(8);
                let mut xy_diff = false;
                for i in 0..8 {
                    let d_off = 0x0C + i * 4;
                    let c_off = 0x2C + i * 4;
                    let (dx, dy) = decode_dpi_3395(&rom[d_off..d_off + 4]);
                    if dx != dy { xy_diff = true; }
                    stages.push(DpiStage { x: dx, y: dy, color: [rom[c_off], rom[c_off + 1], rom[c_off + 2]] });
                }
                let dpi_count = rom[0x02].clamp(1, 8);
                let first_col = stages[0].color;
                let unified_color = stages[..dpi_count as usize].iter().all(|s| s.color == first_col);
                let buttons = (0..11).map(|i| [rom[0x60 + i * 4], rom[0x61 + i * 4], rom[0x62 + i * 4]]).collect();
                let dpi_bri_idx = DPI_BRI_TABLE.iter().position(|&v| v == rom[0x4E]).unwrap_or(9);

                let cfg = MouseConfig {
                    polling_rate: decode_polling_rate(rom[0]).unwrap_or(1000),
                    dpi_count,
                    active_dpi: rom[0x04].min(7),
                    xy_independent: xy_diff,
                    unified_color,
                    lod: rom[0x0A].clamp(1, 2),
                    debounce: rom[0xA9],
                    sleep_sec: (rom[0xAD] as u16) * 10,
                    fixline: rom[0xAF] != 0,
                    ripple: rom[0xB1] != 0,
                    motion_sync: rom[0xAB] != 0,
                    off_light_on_move: rom[0xB3] != 0,
                    stages,
                    dpi_led_mode: rom[0x4C],
                    dpi_led_bri: dpi_bri_idx,
                    dpi_led_speed: rom[0x50].clamp(1, 5),
                    buttons,
                };
                self.saved = Some(cfg.clone());
                self.cfg = Some(cfg);
                self.status_msg = format!("Подключено: {}", dev.path.display());
            }
            Err(e) => self.status_msg = format!("Ошибка чтения EEPROM: {e}"),
        }
        self.push_logs(dev.log);
    }

    fn write_config_diff(dev: &mut MouseDevice, cfg: &MouseConfig, old: &MouseConfig) -> Result<(), String> {
        if cfg.polling_rate != old.polling_rate {
            if let Some(code) = encode_polling_rate(cfg.polling_rate) {
                dev.write_eeprom(0x0000, &encode_pair(code))?;
            }
        }
        if cfg.dpi_count != old.dpi_count { dev.write_eeprom(0x0002, &encode_pair(cfg.dpi_count))?; }
        if cfg.active_dpi != old.active_dpi { dev.write_eeprom(0x0004, &encode_pair(cfg.active_dpi))?; }
        if cfg.lod != old.lod { dev.write_eeprom(0x000A, &encode_pair(cfg.lod))?; }
        for i in 0..8 {
            if cfg.stages[i].x != old.stages[i].x || cfg.stages[i].y != old.stages[i].y {
                let pkt = encode_dpi_3395(cfg.stages[i].x, cfg.stages[i].y)?;
                dev.write_eeprom(0x000C + (i as u16) * 4, &pkt)?;
            }
            if cfg.stages[i].color != old.stages[i].color {
                let c = cfg.stages[i].color;
                dev.write_eeprom(0x002C + (i as u16) * 4, &[c[0], c[1], c[2], checksum(&c)])?;
            }
        }
        if cfg.dpi_led_mode != old.dpi_led_mode || cfg.dpi_led_bri != old.dpi_led_bri || cfg.dpi_led_speed != old.dpi_led_speed {
            if cfg.dpi_led_mode == 0 {
                dev.write_eeprom(0x004C, &encode_pair(0))?;
            } else {
                let m = encode_pair(cfg.dpi_led_mode);
                let b = encode_pair(DPI_BRI_TABLE[cfg.dpi_led_bri]);
                let s = encode_pair(cfg.dpi_led_speed);
                dev.write_eeprom(0x004C, &[m[0], m[1], b[0], b[1], s[0], s[1]])?;
            }
        }
        for i in 0..11 {
            if cfg.buttons[i] != old.buttons[i] {
                let b = cfg.buttons[i];
                dev.write_eeprom(0x0060 + (i as u16) * 4, &[b[0], b[1], b[2], checksum(&b)])?;
            }
        }
        if cfg.debounce != old.debounce { dev.write_eeprom(0x00A9, &encode_pair(cfg.debounce))?; }
        if cfg.motion_sync != old.motion_sync { dev.write_eeprom(0x00AB, &encode_pair(cfg.motion_sync as u8))?; }
        if cfg.sleep_sec != old.sleep_sec {
            dev.write_eeprom(0x00AD, &encode_pair((cfg.sleep_sec / 10).min(255) as u8))?;
        }
        if cfg.fixline != old.fixline { dev.write_eeprom(0x00AF, &encode_pair(cfg.fixline as u8))?; }
        if cfg.ripple != old.ripple { dev.write_eeprom(0x00B1, &encode_pair(cfg.ripple as u8))?; }
        if cfg.off_light_on_move != old.off_light_on_move { dev.write_eeprom(0x00B3, &encode_pair(cfg.off_light_on_move as u8))?; }
        Ok(())
    }

    fn apply(&mut self) {
        let (Some(cfg), Some(old)) = (self.cfg.clone(), self.saved.clone()) else { return; };
        let mut dev = match MouseDevice::open() {
            Ok(d) => d,
            Err(e) => { self.status_msg = format!("Ошибка: {e}"); return; }
        };
        let res = Self::write_config_diff(&mut dev, &cfg, &old);
        self.push_logs(dev.log);
        match res {
            Ok(()) => { self.saved = Some(cfg); self.status_msg = "Настройки сохранены в память мыши".into(); }
            Err(e) => self.status_msg = format!("Ошибка записи: {e}"),
        }
    }

    fn reset_to_factory(&mut self) {
        let mut dev = match MouseDevice::open() {
            Ok(d) => d,
            Err(e) => { self.status_msg = format!("Ошибка: {e}"); return; }
        };
        dev.commit_settings();
        self.push_logs(dev.log);
        std::thread::sleep(Duration::from_millis(200));
        self.sw_effect = SwEffect::None;
        self.reload();
        self.status_msg = "Мышь сброшена к заводским настройкам!".into();
    }

    fn write_macro_to_slot(&mut self, slot: usize, name: &str, steps: &[MacroStep], loop_val: u8) -> Result<(), String> {
        if steps.is_empty() || steps.len() > 70 {
            return Err("Макрос должен содержать от 1 до 70 шагов".into());
        }
        let mut dev = MouseDevice::open().map_err(|e| e.to_string())?;
        let mut buf = Vec::with_capacity(384);
        let utf16: Vec<u16> = name.encode_utf16().take(15).collect();
        buf.push((utf16.len() * 2) as u8);
        for w in &utf16 { buf.extend_from_slice(&w.to_le_bytes()); }
        buf.resize(31, 0);
        buf.push(steps.len() as u8);

        let mut ev_bytes = Vec::with_capacity(steps.len() * 5);
        for st in steps {
            ev_bytes.push((if st.down { 0x80 } else { 0x40 }) | (if st.is_mouse { 0x04 } else { 0x01 }));
            ev_bytes.push(st.code);
            ev_bytes.push(0x00);
            ev_bytes.push((st.delay_ms >> 8) as u8);
            ev_bytes.push((st.delay_ms & 0xFF) as u8);
        }
        let mut sum = steps.len() as u8;
        for &b in &ev_bytes { sum = sum.wrapping_add(b); }
        let ev_crc = 0x55u8.wrapping_sub(sum);
        buf.extend_from_slice(&ev_bytes);
        buf.push(ev_crc);
        buf.extend_from_slice(&[0, 0, 0]);

        let key_entry = [0x06u8, slot as u8, loop_val, checksum(&[0x06, slot as u8, loop_val])];
        let res = (|| -> Result<(), String> {
            dev.write_eeprom(0x0300 + (slot as u16) * 0x180, &buf)?;
            dev.write_eeprom(0x0060 + (slot as u16) * 4, &key_entry)?;
            Ok(())
        })();
        self.push_logs(dev.log);
        if res.is_ok() {
            if let Some(cfg) = &mut self.cfg { cfg.buttons[slot] = [0x06, slot as u8, loop_val]; }
            if let Some(old) = &mut self.saved { old.buttons[slot] = [0x06, slot as u8, loop_val]; }
        }
        res
    }

    fn write_fire_key(&mut self) {
        let slot = self.fire_slot;
        let btn_name = if self.fire_btn == 0x02 { "ПКМ" } else { "ЛКМ" };
        let d = self.fire_delay_ms.max(1);
        let steps = vec![
            MacroStep { is_mouse: true, code: self.fire_btn, down: true, delay_ms: d },
            MacroStep { is_mouse: true, code: self.fire_btn, down: false, delay_ms: d },
        ];
        let loop_val = if self.fire_while_held { 0xFE } else { self.fire_repeat.clamp(1, 253) };
        match self.write_macro_to_slot(slot, &format!("Fire_{btn_name}"), &steps, loop_val) {
            Ok(()) => self.status_msg = format!("Автокликер {btn_name} ({d} мс, ~{} кл/с) записан на {}", 1000 / (d as u32 * 2), slot_label(slot)),
            Err(e) => self.status_msg = format!("Ошибка автокликера: {e}"),
        }
    }

    fn write_macro(&mut self) {
        let loop_val = if self.macro_loop_mode == 0xFE || self.macro_loop_mode == 0xFF {
            self.macro_loop_mode
        } else {
            self.macro_loop_count.clamp(1, 253)
        };
        let slot = self.macro_slot;
        let name = self.macro_name.clone();
        let steps = self.macro_steps.clone();
        match self.write_macro_to_slot(slot, &name, &steps, loop_val) {
            Ok(()) => self.status_msg = format!("Макрос '{name}' записан на {}", slot_label(slot)),
            Err(e) => self.status_msg = format!("Ошибка записи макроса: {e}"),
        }
    }

    fn tick_software_effect(&mut self) {
        if self.sw_effect == SwEffect::None || self.sw_last_tick.elapsed() < Duration::from_millis(self.sw_interval_ms) {
            return;
        }
        self.sw_last_tick = Instant::now();
        let Some(cfg) = &mut self.cfg else { return };
        let active_idx = (cfg.active_dpi as usize).min(7);
        let next_color = match self.sw_effect {
            SwEffect::None => return,
            SwEffect::Rainbow => { self.sw_hue = (self.sw_hue + 24.0) % 360.0; hsv_to_rgb(self.sw_hue) }
            SwEffect::DualColor => { self.sw_dual_toggle = !self.sw_dual_toggle; if self.sw_dual_toggle { self.sw_dual_a } else { self.sw_dual_b } }
            SwEffect::Battery => {
                let pct = self.battery.map(|(p, _)| p).unwrap_or(100);
                if pct > 60 { [0, 255, 0] } else if pct > 25 { [255, 180, 0] } else { [255, 0, 0] }
            }
        };
        if cfg.stages[active_idx].color != next_color {
            if let Ok(mut dev) = MouseDevice::open() {
                if dev.write_eeprom(0x002C + (active_idx as u16) * 4, &[next_color[0], next_color[1], next_color[2], checksum(&next_color)]).is_ok() {
                    cfg.stages[active_idx].color = next_color;
                    if let Some(old) = &mut self.saved { old.stages[active_idx].color = next_color; }
                }
            }
        }
    }
}

fn apply_theme(ctx: &egui::Context, tc: ThemeColors) {
    let mut style = (*ctx.style()).clone();
    let mut v = if tc.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let text_normal = if tc.dark { egui::Color32::from_rgb(232, 234, 240) } else { egui::Color32::from_rgb(28, 32, 40) };

    v.window_fill = tc.bg_main;
    v.panel_fill = tc.bg_main;
    v.extreme_bg_color = if tc.dark { egui::Color32::from_rgb(14, 14, 18) } else { egui::Color32::from_rgb(232, 235, 242) };
    v.selection.bg_fill = tc.accent;
    v.selection.stroke = egui::Stroke::new(1.0_f32, tc.accent_text);

    v.widgets.inactive.bg_fill = tc.widget_bg;
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, text_normal);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.hovered.bg_fill = tc.widget_hover;
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, text_normal);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    v.widgets.active.bg_fill = tc.accent;
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, tc.accent_text);
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);

    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, text_normal);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

fn card(ui: &mut egui::Ui, tc: ThemeColors, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(tc.bg_card)
        .stroke(egui::Stroke::new(1.0_f32, tc.border))
        .corner_radius(10.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn nav_btn(ui: &mut egui::Ui, current: &mut Tab, target: Tab, label: &str, tc: ThemeColors) {
    let active = *current == target;
    let fill = if active { tc.accent } else { tc.widget_bg };
    let txt_col = if active {
        tc.accent_text
    } else if tc.dark {
        egui::Color32::from_rgb(222, 224, 232)
    } else {
        egui::Color32::from_rgb(35, 38, 48)
    };
    let text = egui::RichText::new(label).size(13.5).color(txt_col);
    let btn = egui::Button::new(text).fill(fill).corner_radius(8.0);
    if ui.add_sized([ui.available_width(), 32.0], btn).clicked() {
        *current = target;
    }
}

impl eframe::App for M994App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let tc = self.theme.colors();
        if self.theme_applied != Some(self.theme) {
            apply_theme(ctx, tc);
            self.theme_applied = Some(self.theme);
        }
        if self.logo_tex.is_none() {
            if let Ok(img) = image::load_from_memory(LOGO_BYTES) {
                let mut rgba = img.to_rgba8();
                for px in rgba.pixels_mut() {
                    if px[0] > 235 && px[1] > 235 && px[2] > 235 {
                        px[3] = 0;
                    }
                }
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                self.logo_tex = Some(ctx.load_texture("redragon_logo", ci, egui::TextureOptions::LINEAR));
            }
        }

        self.tick_software_effect();
        if self.sw_effect != SwEffect::None {
            ctx.request_repaint_after(Duration::from_millis(200));
        }

        let (mut do_apply, mut do_fire, mut do_macro, mut do_reset, mut save_prof) = (false, false, false, false, false);
        let (mut load_prof, mut del_prof) = (None::<String>, None::<String>);
        let mut do_toggle_fix: Option<bool> = None;
        let mut do_install_udev = false;
        let mut do_reload = false;
        let mut theme_changed = false;

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(205.0)
            .frame(egui::Frame::default().fill(tc.bg_sidebar).inner_margin(12.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.image(egui::load::SizedTexture::new(tex.id(), egui::vec2(44.0, 44.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("REDRAGON").size(16.0).strong().color(tc.accent));
                        ui.label(egui::RichText::new("M994 3-Mode").size(12.0).color(tc.muted));
                    });
                });

                ui.add_space(6.0);
                card(ui, tc, |ui| {
                    ui.horizontal(|ui| {
                        let (dot_col, dot_txt) = if self.connected {
                            (egui::Color32::from_rgb(34, 197, 94), "● Онлайн")
                        } else {
                            (egui::Color32::from_rgb(234, 179, 8), "● Офлайн")
                        };
                        ui.label(egui::RichText::new(dot_txt).color(dot_col).strong());
                        if let Some((pct, chg)) = self.battery {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("{pct}%{}", if chg { " (заряд)" } else { "" }));
                            });
                        }
                    });
                    if let Some((pct, _)) = self.battery {
                        let col = if pct > 50 {
                            egui::Color32::from_rgb(34, 197, 94)
                        } else if pct > 20 {
                            egui::Color32::from_rgb(234, 179, 8)
                        } else {
                            tc.accent
                        };
                        ui.add(egui::ProgressBar::new(pct as f32 / 100.0).desired_height(6.0).fill(col));
                    }
                });

                ui.add_space(6.0);
                nav_btn(ui, &mut self.tab, Tab::DpiSensor, "DPI и Сенсор", tc);
                nav_btn(ui, &mut self.tab, Tab::Lighting, "Подсветка колёсика", tc);
                nav_btn(ui, &mut self.tab, Tab::Buttons, "Кнопки и Кликер", tc);
                nav_btn(ui, &mut self.tab, Tab::Macros, "Макросы", tc);
                nav_btn(ui, &mut self.tab, Tab::Profiles, "Профили и Сброс", tc);
                nav_btn(ui, &mut self.tab, Tab::SystemLog, "Система и Лог", tc);

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if ui.add_sized([ui.available_width(), 28.0], egui::Button::new("Обновить из мыши")).clicked() {
                        do_reload = true;
                    }
                    ui.add_space(4.0);
                    egui::ComboBox::from_id_salt("sidebar_theme")
                        .width(ui.available_width())
                        .selected_text(format!("Тема: {}", self.theme.name()))
                        .show_ui(ui, |ui| {
                            for t in UiTheme::all() {
                                if ui.selectable_value(&mut self.theme, t, t.name()).changed() {
                                    theme_changed = true;
                                }
                            }
                        });
                    let fix_text = if self.fix_25ms_active {
                        egui::RichText::new("Фикс 25мс: Включён").size(12.0).color(egui::Color32::from_rgb(34, 197, 94))
                    } else {
                        egui::RichText::new("Фикс 25мс: Выкл").size(12.0).color(egui::Color32::from_rgb(234, 179, 8))
                    };
                    ui.label(fix_text);
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(tc.bg_main).inner_margin(14.0))
            .show(ctx, |ui| {
                let mut changed = false;

                egui::ScrollArea::vertical().max_height(ui.available_height() - 44.0).show(ui, |ui| {
                    if self.tab == Tab::SystemLog {
                        card(ui, tc, |ui| {
                            ui.label(egui::RichText::new("Оформление интерфейса").strong().size(15.0));
                            ui.horizontal_wrapped(|ui| {
                                for t in UiTheme::all() {
                                    if ui.selectable_value(&mut self.theme, t, t.name()).changed() {
                                        theme_changed = true;
                                    }
                                }
                            });
                        });
                        ui.add_space(8.0);
                        card(ui, tc, |ui| {
                            ui.label(egui::RichText::new("Системные фиксы для Arch Linux / Hyprland").strong().size(15.0));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Фикс лимита кликов 25 мс (libinput):");
                                if self.fix_25ms_active {
                                    ui.colored_label(egui::Color32::from_rgb(34, 197, 94), "Включён");
                                    if ui.button("Отключить").clicked() { do_toggle_fix = Some(false); }
                                } else {
                                    ui.colored_label(egui::Color32::from_rgb(234, 179, 8), "Выключен");
                                    if ui.button("Включить фикс 25 мс").clicked() { do_toggle_fix = Some(true); }
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Права доступа к мыши (udev):");
                                if self.udev_active {
                                    ui.colored_label(egui::Color32::from_rgb(34, 197, 94), "Установлены");
                                } else {
                                    ui.colored_label(egui::Color32::from_rgb(234, 179, 8), "Не найдены");
                                    if ui.button("Установить udev").clicked() { do_install_udev = true; }
                                }
                            });
                        });
                        ui.add_space(8.0);
                        card(ui, tc, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(format!("HID Debug-лог ({})", self.debug_logs.len())).strong());
                                if ui.button("Очистить").clicked() { self.debug_logs.clear(); }
                            });
                            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                for line in self.debug_logs.iter().rev() { ui.monospace(line); }
                            });
                        });
                    } else if self.tab == Tab::Profiles {
                        card(ui, tc, |ui| {
                            ui.label(egui::RichText::new("Профили (~/.config/m994ctl/profiles)").strong().size(15.0));
                            ui.horizontal(|ui| {
                                ui.label("Имя:");
                                ui.text_edit_singleline(&mut self.profile_name);
                                if ui.button("Сохранить текущий").clicked() { save_prof = true; }
                            });
                            ui.add_space(4.0);
                            for name in &self.profile_list {
                                ui.horizontal(|ui| {
                                    ui.label(name);
                                    if ui.button("Загрузить").clicked() { load_prof = Some(name.clone()); }
                                    if ui.button("Удалить").clicked() { del_prof = Some(name.clone()); }
                                });
                            }
                        });
                        ui.add_space(8.0);
                        card(ui, tc, |ui| {
                            ui.label(egui::RichText::new("Заводской сброс").strong().size(15.0));
                            ui.label("Сбрасывает мышь к заводским настройкам через аппаратную команду 0x09.");
                            ui.horizontal(|ui| {
                                if !self.confirm_reset {
                                    if ui.button("Сбросить к заводским настройкам").clicked() { self.confirm_reset = true; }
                                } else {
                                    if ui.button(egui::RichText::new("Точно сбросить!").color(tc.accent)).clicked() {
                                        do_reset = true;
                                        self.confirm_reset = false;
                                    }
                                    if ui.button("Отмена").clicked() { self.confirm_reset = false; }
                                }
                            });
                        });
                    } else if self.tab == Tab::Macros {
                        card(ui, tc, |ui| {
                            ui.label(egui::RichText::new("Аппаратные макросы (EEPROM 0x0300+)").strong().size(15.0));
                            ui.horizontal(|ui| {
                                ui.label("Кнопка:");
                                egui::ComboBox::from_id_salt("macro_slot").selected_text(slot_label(self.macro_slot)).show_ui(ui, |ui| {
                                    for (i, name) in REAL_BUTTON_SLOTS { ui.selectable_value(&mut self.macro_slot, i, name); }
                                });
                                ui.label("Имя:");
                                ui.text_edit_singleline(&mut self.macro_name);
                            });
                            ui.horizontal(|ui| {
                                ui.label("Повтор:");
                                ui.selectable_value(&mut self.macro_loop_mode, 0xFE, "Пока зажата");
                                ui.selectable_value(&mut self.macro_loop_mode, 0xFF, "До нажатия любой");
                                ui.selectable_value(&mut self.macro_loop_mode, 0x01, "N раз:");
                                if self.macro_loop_mode == 0x01 {
                                    ui.add(egui::DragValue::new(&mut self.macro_loop_count).range(1..=253));
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Пресеты:");
                                if ui.button("Двойной ЛКМ (15 мс)").clicked() {
                                    self.macro_name = "DblClick".into();
                                    self.macro_loop_mode = 0x01;
                                    self.macro_loop_count = 2;
                                    self.macro_steps = vec![
                                        MacroStep { is_mouse: true, code: 0x01, down: true, delay_ms: 15 },
                                        MacroStep { is_mouse: true, code: 0x01, down: false, delay_ms: 15 },
                                    ];
                                }
                                if ui.button("Спам E (30 мс)").clicked() {
                                    self.macro_name = "SpamE".into();
                                    self.macro_loop_mode = 0xFE;
                                    self.macro_steps = vec![
                                        MacroStep { is_mouse: false, code: 0x08, down: true, delay_ms: 30 },
                                        MacroStep { is_mouse: false, code: 0x08, down: false, delay_ms: 30 },
                                    ];
                                }
                            });
                        });
                        ui.add_space(8.0);
                        card(ui, tc, |ui| {
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("new_key").selected_text(MACRO_KEYS[self.new_key_idx].0).show_ui(ui, |ui| {
                                    for (i, (name, _, _)) in MACRO_KEYS.iter().enumerate() { ui.selectable_value(&mut self.new_key_idx, i, *name); }
                                });
                                ui.label("Задержка:");
                                ui.add(egui::DragValue::new(&mut self.new_delay_ms).range(1..=10000));
                                if ui.button("+ Клик").clicked() {
                                    let (_, is_mouse, code) = MACRO_KEYS[self.new_key_idx];
                                    self.macro_steps.push(MacroStep { is_mouse, code, down: true, delay_ms: self.new_delay_ms });
                                    self.macro_steps.push(MacroStep { is_mouse, code, down: false, delay_ms: self.new_delay_ms });
                                }
                                if ui.button("Очистить").clicked() { self.macro_steps.clear(); }
                            });
                            egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                                let mut rem = None;
                                for (idx, st) in self.macro_steps.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        let name = MACRO_KEYS.iter().find(|(_, m, c)| *m == st.is_mouse && *c == st.code).map(|(n, _, _)| *n).unwrap_or("Код");
                                        ui.label(format!("{:>2}. {name} ({}) — {} мс", idx + 1, if st.down { "Нажать" } else { "Отпустить" }, st.delay_ms));
                                        if ui.small_button("✖").clicked() { rem = Some(idx); }
                                    });
                                }
                                if let Some(i) = rem { self.macro_steps.remove(i); }
                            });
                            ui.add_space(6.0);
                            if ui.button("Записать макрос в мышь").clicked() { do_macro = true; }
                        });
                    } else if let Some(cfg) = &mut self.cfg {
                        match self.tab {
                            Tab::DpiSensor => {
                                card(ui, tc, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("DPI и цвета ступеней").strong().size(15.0));
                                        ui.checkbox(&mut cfg.xy_independent, "XY раздельно");
                                        if ui.checkbox(&mut cfg.unified_color, "Единый цвет").changed() && cfg.unified_color {
                                            let c = cfg.stages[(cfg.active_dpi as usize).min(7)].color;
                                            for st in &mut cfg.stages { st.color = c; }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Ступеней:");
                                        for n in 1..=8u8 { ui.selectable_value(&mut cfg.dpi_count, n, format!("{n}")); }
                                    });
                                    if cfg.active_dpi >= cfg.dpi_count { cfg.active_dpi = cfg.dpi_count - 1; }
                                    for i in 0..cfg.dpi_count as usize {
                                        let n = i as u8;
                                        ui.horizontal(|ui| {
                                            ui.radio_value(&mut cfg.active_dpi, n, format!("DPI {}", i + 1));
                                            if cfg.xy_independent {
                                                ui.add(egui::Slider::new(&mut cfg.stages[i].x, 50..=26000).step_by(50.0).prefix("X: "));
                                                ui.add(egui::Slider::new(&mut cfg.stages[i].y, 50..=26000).step_by(50.0).prefix("Y: "));
                                            } else if ui.add(egui::Slider::new(&mut cfg.stages[i].x, 50..=26000).step_by(50.0).suffix(" DPI")).changed() {
                                                cfg.stages[i].y = cfg.stages[i].x;
                                            }
                                            if ui.color_edit_button_srgb(&mut cfg.stages[i].color).changed() && cfg.unified_color {
                                                let c = cfg.stages[i].color;
                                                for st in &mut cfg.stages { st.color = c; }
                                            }
                                        });
                                    }
                                });
                                ui.add_space(8.0);
                                card(ui, tc, |ui| {
                                    ui.label(egui::RichText::new("Сенсор и производительность").strong().size(15.0));
                                    ui.horizontal(|ui| {
                                        ui.label("Опрос:");
                                        for hz in [125u16, 250, 500, 1000] { ui.selectable_value(&mut cfg.polling_rate, hz, format!("{hz} Hz")); }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("LOD:");
                                        ui.selectable_value(&mut cfg.lod, 1, "1 мм");
                                        ui.selectable_value(&mut cfg.lod, 2, "2 мм");
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Debounce:");
                                        ui.add(egui::Slider::new(&mut cfg.debounce, 0..=20).suffix(" ms"));
                                        if cfg.debounce < 8 { ui.colored_label(egui::Color32::from_rgb(234, 179, 8), "⚠ возможен дабл-клик"); }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Сон:");
                                        ui.add(egui::Slider::new(&mut cfg.sleep_sec, 10..=600).step_by(10.0).suffix(" s"));
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.checkbox(&mut cfg.motion_sync, "Motion Sync");
                                        ui.checkbox(&mut cfg.fixline, "Angle Snapping");
                                        ui.checkbox(&mut cfg.ripple, "Ripple Control");
                                    });
                                });
                            }
                            Tab::Lighting => {
                                card(ui, tc, |ui| {
                                    ui.label(egui::RichText::new("Аппаратная подсветка колёсика (эффект DPI)").strong().size(15.0));
                                    ui.horizontal(|ui| {
                                        ui.label("Режим:");
                                        for (m, name) in [(0, "Выкл"), (1, "Постоянный"), (2, "Дыхание")] {
                                            ui.selectable_value(&mut cfg.dpi_led_mode, m, name);
                                        }
                                    });
                                    let active_idx = (cfg.active_dpi as usize).min(7);
                                    ui.horizontal(|ui| {
                                        ui.label("Цвет колёсика:");
                                        if ui.color_edit_button_srgb(&mut cfg.stages[active_idx].color).changed() && cfg.unified_color {
                                            let c = cfg.stages[active_idx].color;
                                            for st in &mut cfg.stages { st.color = c; }
                                        }
                                        if ui.checkbox(&mut cfg.unified_color, "Единый цвет для всех ступеней").changed() && cfg.unified_color {
                                            let c = cfg.stages[active_idx].color;
                                            for st in &mut cfg.stages { st.color = c; }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Яркость (1..10):");
                                        let mut lvl = cfg.dpi_led_bri + 1;
                                        if ui.add(egui::Slider::new(&mut lvl, 1..=10)).changed() { cfg.dpi_led_bri = lvl - 1; }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Скорость дыхания:");
                                        ui.add(egui::Slider::new(&mut cfg.dpi_led_speed, 1..=5));
                                    });
                                    ui.checkbox(&mut cfg.off_light_on_move, "Выключать подсветку при движении");
                                });
                                ui.add_space(8.0);
                                card(ui, tc, |ui| {
                                    ui.label(egui::RichText::new("Программные эффекты (пока открыто окно)").strong().size(15.0));
                                    ui.horizontal_wrapped(|ui| {
                                        ui.selectable_value(&mut self.sw_effect, SwEffect::None, "Выкл");
                                        ui.selectable_value(&mut self.sw_effect, SwEffect::Rainbow, "Радуга (цикл)");
                                        ui.selectable_value(&mut self.sw_effect, SwEffect::DualColor, "Два цвета");
                                        ui.selectable_value(&mut self.sw_effect, SwEffect::Battery, "Индикатор батареи");
                                    });
                                    if self.sw_effect == SwEffect::DualColor {
                                        ui.horizontal(|ui| {
                                            ui.label("Цвет A:");
                                            ui.color_edit_button_srgb(&mut self.sw_dual_a);
                                            ui.label("Цвет B:");
                                            ui.color_edit_button_srgb(&mut self.sw_dual_b);
                                        });
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label("Интервал обновления:");
                                        ui.add(egui::Slider::new(&mut self.sw_interval_ms, 500..=5000).suffix(" ms"));
                                    });
                                });
                            }
                            Tab::Buttons => {
                                card(ui, tc, |ui| {
                                    ui.label(egui::RichText::new("Автокликер (ЛКМ / ПКМ)").strong().size(15.0));
                                    ui.horizontal(|ui| {
                                        ui.label("Кнопка:");
                                        egui::ComboBox::from_id_salt("fire_slot").selected_text(slot_label(self.fire_slot)).show_ui(ui, |ui| {
                                            for (i, name) in REAL_BUTTON_SLOTS { ui.selectable_value(&mut self.fire_slot, i, name); }
                                        });
                                        ui.label("Кликает:");
                                        ui.selectable_value(&mut self.fire_btn, 0x01, "ЛКМ");
                                        ui.selectable_value(&mut self.fire_btn, 0x02, "ПКМ");
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Интервал:");
                                        ui.add(egui::Slider::new(&mut self.fire_delay_ms, 1..=255).suffix(" ms"));
                                        ui.label(format!("~{} кл/с", 1000 / (self.fire_delay_ms.max(1) as u32 * 2)));
                                        for ms in [8u16, 10, 15, 25, 50] {
                                            if ui.small_button(format!("{ms}")).clicked() { self.fire_delay_ms = ms; }
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.checkbox(&mut self.fire_while_held, "Пока зажата");
                                        if !self.fire_while_held {
                                            ui.label("Раз:");
                                            ui.add(egui::DragValue::new(&mut self.fire_repeat).range(1..=50));
                                        }
                                        if ui.button("Записать автокликер").clicked() { do_fire = true; }
                                    });
                                    if !self.fix_25ms_active {
                                        ui.colored_label(egui::Color32::from_rgb(234, 179, 8), "⚠ Фикс 25 мс выключен — быстрее 26 мс может слипаться (включите в «Система и Лог»).");
                                    }
                                });
                                ui.add_space(8.0);
                                card(ui, tc, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Переназначение кнопок (6 программируемых)").strong().size(15.0));
                                        egui::ComboBox::from_id_salt("test_slot").selected_text(slot_label(self.test_slot)).show_ui(ui, |ui| {
                                            for (i, name) in REAL_BUTTON_SLOTS { ui.selectable_value(&mut self.test_slot, i, name); }
                                        });
                                        if ui.small_button("Тест ПКМ").clicked() {
                                            cfg.buttons[self.test_slot] = [0x01, 0x02, 0x00];
                                            do_apply = true;
                                        }
                                    });
                                    for (i, name) in REAL_BUTTON_SLOTS {
                                        ui.horizontal(|ui| {
                                            ui.label(format!("{:<26}:", name));
                                            let cur = cfg.buttons[i];
                                            egui::ComboBox::from_id_salt(format!("btn_{i}"))
                                                .selected_text(format!("{} ({:02x} {:02x} {:02x})", button_preset_name(cur), cur[0], cur[1], cur[2]))
                                                .show_ui(ui, |ui| {
                                                    for (label, val) in BUTTON_PRESETS { ui.selectable_value(&mut cfg.buttons[i], val, label); }
                                                });
                                        });
                                    }
                                    ui.collapsing("Колесо и резерв платы", |ui| {
                                        for (i, name) in EXTRA_SLOTS {
                                            ui.horizontal(|ui| {
                                                ui.label(format!("{:<26}:", name));
                                                let cur = cfg.buttons[i];
                                                egui::ComboBox::from_id_salt(format!("btn_{i}"))
                                                    .selected_text(format!("{} ({:02x} {:02x} {:02x})", button_preset_name(cur), cur[0], cur[1], cur[2]))
                                                    .show_ui(ui, |ui| {
                                                        for (label, val) in BUTTON_PRESETS { ui.selectable_value(&mut cfg.buttons[i], val, label); }
                                                    });
                                            });
                                        }
                                    });
                                });
                            }
                            Tab::Macros | Tab::Profiles | Tab::SystemLog => {}
                        }
                        changed = self.saved.as_ref() != Some(cfg);
                    } else {
                        card(ui, tc, |ui| { ui.label(&self.status_msg); });
                    }
                });

                ui.add_space(4.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if !matches!(self.tab, Tab::SystemLog | Tab::Macros | Tab::Profiles) && self.cfg.is_some() {
                        let apply_btn = egui::Button::new(
                            egui::RichText::new("Применить настройки").strong().color(if changed { tc.accent_text } else { tc.muted })
                        ).fill(if changed { tc.accent } else { tc.widget_bg });
                        if ui.add_enabled(changed, apply_btn).clicked() { do_apply = true; }
                    }
                    ui.label(egui::RichText::new(&self.status_msg).color(tc.status_text));
                });
            });

        if theme_changed { self.save_theme(); }
        if do_reload { self.check_system_fixes(); self.reload(); }
        if do_apply { self.apply(); }
        if do_fire { self.write_fire_key(); }
        if do_macro { self.write_macro(); }
        if do_reset { self.reset_to_factory(); }
        if let Some(en) = do_toggle_fix { self.toggle_25ms_fix(en); }
        if do_install_udev { self.install_udev_rule(); }
        if save_prof {
            let saved_ok = if let Some(cfg) = &self.cfg {
                let path = Self::profiles_dir().join(format!("{}.cfg", self.profile_name.trim()));
                match fs::write(&path, cfg.serialize_text()) {
                    Ok(()) => { self.status_msg = format!("Профиль '{}' сохранён", self.profile_name); true }
                    Err(e) => { self.status_msg = format!("Ошибка сохранения: {e}"); false }
                }
            } else { false };
            if saved_ok { self.refresh_profiles(); }
        }
        if let Some(name) = load_prof {
            if let Ok(txt) = fs::read_to_string(Self::profiles_dir().join(format!("{name}.cfg"))) {
                if let Ok(loaded) = MouseConfig::deserialize_text(&txt) {
                    self.cfg = Some(loaded);
                    self.apply();
                }
            }
        }
        if let Some(name) = del_prof {
            let _ = fs::remove_file(Self::profiles_dir().join(format!("{name}.cfg")));
            self.refresh_profiles();
        }
    }
}

fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(LOGO_BYTES).ok().map(|img| {
        let mut rgba = img.to_rgba8();
        for px in rgba.pixels_mut() {
            if px[0] > 235 && px[1] > 235 && px[2] > 235 {
                px[3] = 0;
            }
        }
        let (w, h) = rgba.dimensions();
        egui::IconData { rgba: rgba.into_raw(), width: w, height: h }
    });
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([840.0, 640.0]);
    if let Some(ic) = icon {
        viewport = viewport.with_icon(ic);
    }
    let opts = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Redragon M994 Configurator", opts, Box::new(|_cc| Ok(Box::new(M994App::new()))))
}