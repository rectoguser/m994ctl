use m994ctl::{hid, proto};

use clap::{Parser, Subcommand};
use hid::MouseDevice;
use proto::{
    checksum, decode_dpi_3395, decode_polling_rate, encode_dpi_3395, encode_pair,
    encode_polling_rate,
};

#[derive(Parser)]
#[command(name = "m994ctl", about = "Конфигуратор мыши Areson 25A7 (M994) для Linux")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Показать статус, батарею, все ступени DPI и настройки
    Status,
    /// Дамп EEPROM (0x0000..0x00B5)
    Dump,
    /// Установить частоту опроса (125, 250, 500, 1000 Hz)
    Rate { hz: u16 },
    /// Настройки DPI
    Dpi {
        #[command(subcommand)]
        sub: DpiCmd,
    },
    /// Установить цвет ступени DPI (1..8, HEX вроде ff0000)
    Color { stage: usize, hex: String },
    /// Установить debounce в мс (0..20)
    Debounce { ms: u8 },
    /// Установить LOD (1 или 2)
    Lod { level: u8 },
    /// Установить время сна в секундах (кратно 10, напр. 60)
    Sleep { seconds: u16 },
    /// Angle Snapping (FixLine): true/false
    Fixline { enabled: bool },
    /// Ripple Control: true/false
    Ripple { enabled: bool },
}

#[derive(Subcommand)]
enum DpiCmd {
    /// Задать DPI для ступени (1..8)
    Set { stage: usize, dpi: u32 },
    /// Выбрать активную ступень (1..8)
    Active { stage: usize },
    /// Задать кол-во активных ступеней (1..8)
    Count { count: u8 },
}

fn parse_hex_rgb(s: &str) -> Result<[u8; 3], String> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return Err("Ожидается 6 hex-символов, например ff0000".into());
    }
    let r = u8::from_str_radix(&s[0..2], 16).map_err(|e| e.to_string())?;
    let g = u8::from_str_radix(&s[2..4], 16).map_err(|e| e.to_string())?;
    let b = u8::from_str_radix(&s[4..6], 16).map_err(|e| e.to_string())?;
    Ok([r, g, b])
}

fn main() {
    let cli = Cli::parse();
    let mut dev = MouseDevice::open().unwrap_or_else(|e| {
        eprintln!("Ошибка открытия устройства: {e}");
        std::process::exit(1);
    });

    let res: Result<(), String> = (|| match cli.cmd {
        Command::Status => {
            println!("Устройство:   {}", dev.path.display());
            let conn = dev.get_connect_status()?;
            println!("Подключена:   {}", if conn { "да" } else { "нет (спит)" });
            let (pct, chg) = dev.get_battery()?;
            println!("Батарея:      {pct}%{}", if chg { " (заряжается)" } else { "" });

            let rom = dev.read_eeprom(0x0000, 0xB5)?;
            let rate = decode_polling_rate(rom[0])
                .map(|h| format!("{h} Hz"))
                .unwrap_or_else(|| format!("unknown ({})", rom[0]));
            println!("Опрос:        {rate}");
            println!("LOD:          {}", rom[0x0A]);
            println!("Debounce:     {} ms", rom[0xA9]);
            println!("Сон:          {} s", rom[0xAD] as u16 * 10);
            println!("FixLine:      {}", rom[0xAF] != 0);
            println!("Ripple:       {}", rom[0xB1] != 0);
            println!("DPI-ступеней: {}, активная: {}", rom[0x02], rom[0x04] + 1);

            for i in 0..(rom[0x02] as usize).min(8) {
                let d_off = 0x0C + i * 4;
                let c_off = 0x2C + i * 4;
                let (dx, dy) = decode_dpi_3395(&rom[d_off..d_off + 4]);
                let marker = if i == rom[0x04] as usize { "*" } else { " " };
                println!(
                    "  {marker} [{}] {:>5}x{:<5} DPI  #{:02x}{:02x}{:02x}",
                    i + 1,
                    dx,
                    dy,
                    rom[c_off],
                    rom[c_off + 1],
                    rom[c_off + 2]
                );
            }
            Ok(())
        }
        Command::Dump => {
            let rom = dev.read_eeprom(0x0000, 0xB5)?;
            for (i, chunk) in rom.chunks(16).enumerate() {
                print!("{:04x}: ", i * 16);
                for b in chunk {
                    print!("{b:02x} ");
                }
                println!();
            }
            Ok(())
        }
        Command::Rate { hz } => {
            let code = encode_polling_rate(hz)
                .ok_or_else(|| "Допустимые значения: 125, 250, 500, 1000".to_string())?;
            dev.write_eeprom(0x0000, &encode_pair(code))?;
            println!("Частота опроса: {hz} Hz");
            Ok(())
        }
        Command::Dpi { sub } => match sub {
            DpiCmd::Set { stage, dpi } => {
                if !(1..=8).contains(&stage) {
                    return Err("Ступень должна быть 1..=8".into());
                }
                let pkt = encode_dpi_3395(dpi, dpi)?;
                let addr = 0x000C + ((stage - 1) as u16) * 4;
                dev.write_eeprom(addr, &pkt)?;
                println!("Ступень {stage}: {dpi} DPI");
                Ok(())
            }
            DpiCmd::Active { stage } => {
                if !(1..=8).contains(&stage) {
                    return Err("Ступень должна быть 1..=8".into());
                }
                dev.write_eeprom(0x0004, &encode_pair((stage - 1) as u8))?;
                println!("Активная ступень: {stage}");
                Ok(())
            }
            DpiCmd::Count { count } => {
                if !(1..=8).contains(&count) {
                    return Err("Количество ступеней должно быть 1..=8".into());
                }
                dev.write_eeprom(0x0002, &encode_pair(count))?;
                println!("Кол-во ступеней DPI: {count}");
                Ok(())
            }
        },
        Command::Color { stage, hex } => {
            if !(1..=8).contains(&stage) {
                return Err("Ступень должна быть 1..=8".into());
            }
            let [r, g, b] = parse_hex_rgb(&hex)?;
            let pkt = [r, g, b, checksum(&[r, g, b])];
            let addr = 0x002C + ((stage - 1) as u16) * 4;
            dev.write_eeprom(addr, &pkt)?;
            println!("Цвет ступени {stage}: #{r:02x}{g:02x}{b:02x}");
            Ok(())
        }
        Command::Debounce { ms } => {
            dev.write_eeprom(0x00A9, &encode_pair(ms))?;
            println!("Debounce: {ms} ms");
            Ok(())
        }
        Command::Lod { level } => {
            if !(1..=2).contains(&level) {
                return Err("LOD должен быть 1 или 2".into());
            }
            dev.write_eeprom(0x000A, &encode_pair(level))?;
            println!("LOD: {level}");
            Ok(())
        }
        Command::Sleep { seconds } => {
            let val = (seconds / 10).min(255) as u8;
            dev.write_eeprom(0x00AD, &encode_pair(val))?;
            println!("Таймер сна: {} s", val as u16 * 10);
            Ok(())
        }
        Command::Fixline { enabled } => {
            dev.write_eeprom(0x00AF, &encode_pair(enabled as u8))?;
            println!("FixLine: {enabled}");
            Ok(())
        }
        Command::Ripple { enabled } => {
            dev.write_eeprom(0x00B1, &encode_pair(enabled as u8))?;
            println!("Ripple: {enabled}");
            Ok(())
        }
    })();

    if let Err(e) = res {
        eprintln!("Ошибка: {e}");
        std::process::exit(1);
    }
}