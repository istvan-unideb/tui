//! Rendszerinformációs modul.
//! Felelős az operációs rendszer (Linux) és a Raspberry Pi hardveres szenzorainak
//! (RAM, Tárhely, CPU Hőmérséklet) közvetlen, alacsony szintű olvasásáért.

/// Lekérdezi a rendszermemória (RAM) használati statisztikáit.
/// A Linux `/proc/meminfo` fájlját dolgozza fel.
/// Visszatérési érték: `(Total GB, Used GB, Free GB)`
pub fn get_ram_info_gb() -> (f64, f64, f64) {
    let mut total_kb = 0.0;
    let mut available_kb = 0.0;

    if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                if let Some(kb_str) = line.split_whitespace().nth(1) {
                    total_kb = kb_str.parse::<f64>().unwrap_or(0.0);
                }
            } else if line.starts_with("MemAvailable:") {
                if let Some(kb_str) = line.split_whitespace().nth(1) {
                    available_kb = kb_str.parse::<f64>().unwrap_or(0.0);
                }
            }
        }
    }
    
    let total_gb = total_kb / (1024.0 * 1024.0);
    let free_gb = available_kb / (1024.0 * 1024.0);
    let used_gb = if total_gb > 0.0 { total_gb - free_gb } else { 0.0 };
    
    (total_gb, used_gb, free_gb)
}

/// Lekérdezi a gyökérfájlrendszer (SD kártya) tárhely statisztikáit.
/// A `df -k /` parancs futtatásával nyerjük ki az adatokat.
/// Visszatérési érték: `(Total GB, Used GB, Free GB)`
pub fn get_disk_info_gb() -> (f64, f64, f64) {
    if let Ok(output) = std::process::Command::new("df").arg("-k").arg("/").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        if lines.len() >= 2 {
            let parts: Vec<&str> = lines[1].split_whitespace().collect();
            if parts.len() >= 4 {
                // df -k kimenete 1K-blokkokban van, ezt váltjuk át Gigabyte-ra (1024*1024)
                if let (Ok(total_kb), Ok(used_kb), Ok(free_kb)) = (parts[1].parse::<f64>(), parts[2].parse::<f64>(), parts[3].parse::<f64>()) {
                    return (total_kb / 1048576.0, used_kb / 1048576.0, free_kb / 1048576.0);
                }
            }
        }
    }
    (0.0, 0.0, 0.0)
}

/// Lekérdezi a CPU (SoC) pillanatnyi hőmérsékletét Celsius fokban a Linux kernel API-n keresztül.
pub fn get_cpu_temp_celsius() -> f64 {
    if let Ok(temp_str) = std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp") {
        if let Ok(milli_celsius) = temp_str.trim().parse::<f64>() {
            return milli_celsius / 1000.0;
        }
    }
    0.0
}