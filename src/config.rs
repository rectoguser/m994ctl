#[derive(Clone, PartialEq)]
pub struct DpiStage {
    pub x: u32,
    pub y: u32,
    pub color: [u8; 3],
}

#[derive(Clone, PartialEq)]
pub struct MacroStep {
    pub is_mouse: bool,
    pub code: u8,
    pub down: bool,
    pub delay_ms: u16,
}

#[derive(Clone, PartialEq)]
pub struct MouseConfig {
    pub polling_rate: u16,
    pub dpi_count: u8,
    pub active_dpi: u8,
    pub xy_independent: bool,
    pub unified_color: bool,
    pub lod: u8,
    pub debounce: u8,
    pub sleep_sec: u16,
    pub fixline: bool,
    pub ripple: bool,
    pub motion_sync: bool,
    pub off_light_on_move: bool,
    pub stages: Vec<DpiStage>,
    pub dpi_led_mode: u8,
    pub dpi_led_bri: usize,
    pub dpi_led_speed: u8,
    pub buttons: Vec<[u8; 3]>,
}

impl MouseConfig {
    pub fn factory_default() -> Self {
        let default_dpis = [1000, 2000, 4000, 8000, 26000, 1600, 3200, 6400];
        let default_cols = [
            [0xFF, 0x00, 0x00],
            [0x00, 0x00, 0xFF],
            [0x00, 0xFF, 0x00],
            [0xFF, 0x00, 0xFF],
            [0xFF, 0xFF, 0x00],
            [0x00, 0xFF, 0xFF],
            [0xFF, 0x80, 0x00],
            [0xFF, 0xFF, 0xFF],
        ];
        let stages = (0..8)
            .map(|i| DpiStage {
                x: default_dpis[i],
                y: default_dpis[i],
                color: default_cols[i],
            })
            .collect();
        let buttons = vec![
            [0x01, 0x01, 0x00],
            [0x01, 0x02, 0x00],
            [0x01, 0x04, 0x00],
            [0x01, 0x08, 0x00],
            [0x01, 0x10, 0x00],
            [0x02, 0x01, 0x00],
            [0x00, 0x00, 0x00],
            [0x08, 0x00, 0x00],
            [0x00, 0x00, 0x00],
            [0x02, 0x02, 0x00],
            [0x02, 0x03, 0x00],
        ];
        Self {
            polling_rate: 1000,
            dpi_count: 5,
            active_dpi: 1,
            xy_independent: false,
            unified_color: false,
            lod: 1,
            debounce: 8,
            sleep_sec: 60,
            fixline: false,
            ripple: false,
            motion_sync: true,
            off_light_on_move: false,
            stages,
            dpi_led_mode: 1,
            dpi_led_bri: 9,
            dpi_led_speed: 3,
            buttons,
        }
    }

    pub fn serialize_text(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("polling_rate={}\n", self.polling_rate));
        s.push_str(&format!("dpi_count={}\n", self.dpi_count));
        s.push_str(&format!("active_dpi={}\n", self.active_dpi));
        s.push_str(&format!("xy_independent={}\n", self.xy_independent));
        s.push_str(&format!("unified_color={}\n", self.unified_color));
        s.push_str(&format!("lod={}\n", self.lod));
        s.push_str(&format!("debounce={}\n", self.debounce));
        s.push_str(&format!("sleep_sec={}\n", self.sleep_sec));
        s.push_str(&format!("fixline={}\n", self.fixline));
        s.push_str(&format!("ripple={}\n", self.ripple));
        s.push_str(&format!("motion_sync={}\n", self.motion_sync));
        s.push_str(&format!("off_light_on_move={}\n", self.off_light_on_move));
        s.push_str(&format!("dpi_led_mode={}\n", self.dpi_led_mode));
        s.push_str(&format!("dpi_led_bri={}\n", self.dpi_led_bri));
        s.push_str(&format!("dpi_led_speed={}\n", self.dpi_led_speed));
        for (i, st) in self.stages.iter().enumerate() {
            s.push_str(&format!(
                "stage{i}={},{},{:02x}{:02x}{:02x}\n",
                st.x, st.y, st.color[0], st.color[1], st.color[2]
            ));
        }
        for (i, b) in self.buttons.iter().enumerate() {
            s.push_str(&format!("btn{i}={:02x},{:02x},{:02x}\n", b[0], b[1], b[2]));
        }
        s
    }

    pub fn deserialize_text(text: &str) -> Result<Self, String> {
        let mut cfg = Self::factory_default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "polling_rate" => cfg.polling_rate = v.parse().unwrap_or(1000),
                "dpi_count" => cfg.dpi_count = v.parse::<u8>().unwrap_or(5).clamp(1, 8),
                "active_dpi" => cfg.active_dpi = v.parse::<u8>().unwrap_or(1).clamp(1, 8),
                "xy_independent" => cfg.xy_independent = v == "true",
                "unified_color" => cfg.unified_color = v == "true",
                "lod" => cfg.lod = v.parse::<u8>().unwrap_or(1).clamp(1, 2),
                "debounce" => cfg.debounce = v.parse().unwrap_or(8),
                "sleep_sec" => cfg.sleep_sec = v.parse().unwrap_or(60),
                "fixline" => cfg.fixline = v == "true",
                "ripple" => cfg.ripple = v == "true",
                "motion_sync" => cfg.motion_sync = v == "true",
                "off_light_on_move" => cfg.off_light_on_move = v == "true",
                "dpi_led_mode" => cfg.dpi_led_mode = v.parse().unwrap_or(1),
                "dpi_led_bri" => cfg.dpi_led_bri = v.parse::<usize>().unwrap_or(9).min(9),
                "dpi_led_speed" => cfg.dpi_led_speed = v.parse::<u8>().unwrap_or(3).clamp(1, 5),
                s if s.starts_with("stage") => {
                    if let Ok(idx) = s[5..].parse::<usize>() {
                        let parts: Vec<&str> = v.split(',').collect();
                        if idx < 8 && parts.len() == 3 && parts[2].len() == 6 {
                            let x = parts[0].parse().unwrap_or(1000);
                            let y = parts[1].parse().unwrap_or(1000);
                            let r = u8::from_str_radix(&parts[2][0..2], 16).unwrap_or(255);
                            let g = u8::from_str_radix(&parts[2][2..4], 16).unwrap_or(0);
                            let b = u8::from_str_radix(&parts[2][4..6], 16).unwrap_or(0);
                            cfg.stages[idx] = DpiStage { x, y, color: [r, g, b] };
                        }
                    }
                }
                b if b.starts_with("btn") => {
                    if let Ok(idx) = b[3..].parse::<usize>() {
                        let parts: Vec<&str> = v.split(',').collect();
                        if idx < cfg.buttons.len() && parts.len() == 3 {
                            let t = u8::from_str_radix(parts[0], 16).unwrap_or(0);
                            let c = u8::from_str_radix(parts[1], 16).unwrap_or(0);
                            let p = u8::from_str_radix(parts[2], 16).unwrap_or(0);
                            cfg.buttons[idx] = [t, c, p];
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(cfg)
    }
}

pub const DPI_BRI_TABLE: [u8; 10] = [0x10, 0x1E, 0x3C, 0x5A, 0x80, 0x96, 0xB4, 0xD2, 0xE6, 0xFF];

pub fn hsv_to_rgb(h: f32) -> [u8; 3] {
    let x = 1.0 - ((h / 60.0) % 2.0 - 1.0).abs();
    let (r, g, b) = match (h as u32) / 60 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}

pub fn button_preset_name(b: [u8; 3]) -> &'static str {
    match b {
        [0x00, 0x00, 0x00] => "Отключена",
        [0x01, 0x01, 0x00] => "Левая кнопка (ЛКМ)",
        [0x01, 0x02, 0x00] => "Правая кнопка (ПКМ)",
        [0x01, 0x04, 0x00] => "Средняя кнопка (СКМ)",
        [0x01, 0x08, 0x00] => "Назад (Back)",
        [0x01, 0x10, 0x00] => "Вперёд (Forward)",
        [0x02, 0x01, 0x00] => "Двойной клик",
        [0x02, 0x02, 0x00] => "Прокрутка вверх",
        [0x02, 0x03, 0x00] => "Прокрутка вниз",
        [0x05, _, _] => "Комбо",
        [0x06, _, _] => "Макрос / Автокликер",
        [0x08, 0x00, 0x00] => "DPI Loop",
        [0x08, 0x01, 0x00] => "DPI +",
        [0x08, 0x02, 0x00] => "DPI -",
        _ => "Другое",
    }
}

pub const REAL_BUTTON_SLOTS: [(usize, &str); 6] = [
    (0, "1. Левая кнопка (ЛКМ)"),
    (1, "2. Правая кнопка (ПКМ)"),
    (2, "3. Колёсико (клик)"),
    (3, "4. Боковая 1 (Назад)"),
    (4, "5. Боковая 2 (Вперёд)"),
    (7, "6. Кнопка DPI"),
];

pub const EXTRA_SLOTS: [(usize, &str); 5] = [
    (9, "Колесо вверх"),
    (10, "Колесо вниз"),
    (5, "Резерв платы A (слот 6)"),
    (6, "Резерв платы B (слот 7)"),
    (8, "Резерв платы C (слот 9)"),
];

pub fn slot_label(idx: usize) -> &'static str {
    for (i, name) in REAL_BUTTON_SLOTS {
        if i == idx { return name; }
    }
    for (i, name) in EXTRA_SLOTS {
        if i == idx { return name; }
    }
    "Кнопка"
}

pub const MACRO_KEYS: [(&str, bool, u8); 15] = [
    ("ЛКМ", true, 0x01),
    ("ПКМ", true, 0x02),
    ("СКМ", true, 0x04),
    ("Клавиша A", false, 0x04),
    ("Клавиша E", false, 0x08),
    ("Клавиша F", false, 0x09),
    ("Клавиша R", false, 0x15),
    ("Клавиша W", false, 0x1A),
    ("Клавиша 1", false, 0x1E),
    ("Клавиша 2", false, 0x1F),
    ("Enter", false, 0x28),
    ("Escape", false, 0x29),
    ("Tab", false, 0x2B),
    ("Space", false, 0x2C),
    ("F1", false, 0x3A),
];
pub const BUTTON_PRESETS: [(&str, [u8; 3]); 12] = [
    ("Левая кнопка (ЛКМ)", [0x01, 0x01, 0x00]),
    ("Правая кнопка (ПКМ)", [0x01, 0x02, 0x00]),
    ("Средняя кнопка (СКМ)", [0x01, 0x04, 0x00]),
    ("Назад (Back)", [0x01, 0x08, 0x00]),
    ("Вперёд (Forward)", [0x01, 0x10, 0x00]),
    ("Двойной клик", [0x02, 0x01, 0x00]),
    ("Прокрутка вверх", [0x02, 0x02, 0x00]),
    ("Прокрутка вниз", [0x02, 0x03, 0x00]),
    ("DPI Loop", [0x08, 0x00, 0x00]),
    ("DPI +", [0x08, 0x01, 0x00]),
    ("DPI -", [0x08, 0x02, 0x00]),
    ("Отключена", [0x00, 0x00, 0x00]),
];
