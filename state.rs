//! Alkalmazás állapotkezelő modul.
//! Ez a modul tartalmazza azt az adatstruktúrát, amelyet a háttérfolyamatok frissítenek, 
//! a felhasználói felület (UI) pedig kiolvas a rajzoláshoz.

/// A TUI teljes, globális állapota.
/// A szálbiztos hozzáférés érdekében futásidőben egy `Arc<Mutex<AppState>>` burkolót kap.
pub struct AppState {
    pub hostname: String,
    pub is_commissioned: bool,
    pub alarm_active: bool,
    pub service_mode: bool,
    pub power_source: String,
    pub battery_pct: u16,
    pub voltage: f64,
    pub signal_strength: u16,
    pub rssi: i32,
    pub cpu_temp: f64,
    pub ram_usage: f64,
    pub ram_used: f64,
    pub ram_free: f64,
    pub disk_usage: f64,
    pub disk_used: f64,
    pub disk_total: f64,
    pub disk_free: f64,
    pub ups_voltage: f64,
    pub ups_capacity: u16,
    pub last_rotation_time: String,
    
    /// Az elmúlt 200 másodperc akkumulátor töltöttségi adatai a diagram rajzolásához.
    pub battery_history: Vec<u64>,
    /// Az elmúlt 200 másodperc jelerősségi (RSSI) adatai a diagram rajzolásához.
    pub rssi_history: Vec<u64>,
    /// A legutóbbi 50 hálózati/rendszeresemény naplója.
    pub recent_events: Vec<String>,
    
    pub fan_pwm: u16,
    pub light_pwm: u16,
    pub tilt: f64,
}

impl AppState {
    /// Létrehozza az állapot alapértelmezett, üres verzióját (indulási állapot).
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let hostname = std::fs::read_to_string("/etc/hostname")
            .unwrap_or_else(|_| "ismeretlen".to_string())
            .trim()
            .to_string();

        Self {
            hostname,
            is_commissioned: false,
            alarm_active: false,
            service_mode: false,
            power_source: "ismeretlen".to_string(),
            battery_pct: 0,
            voltage: 0.0,
            signal_strength: 0,
            rssi: -99,
            cpu_temp: 0.0,
            ram_usage: 0.0,
            ram_used: 0.0,
            ram_free: 0.0,
            disk_usage: 0.0,
            disk_used: 0.0,
            disk_total: 0.0,
            disk_free: 0.0,
            ups_voltage: 0.0,
            ups_capacity: 0,
            last_rotation_time: "ismeretlen".to_string(),
            battery_history: Vec::with_capacity(200),
            rssi_history: Vec::with_capacity(200),
            recent_events: Vec::with_capacity(50),
            fan_pwm: 0,
            light_pwm: 0,
            tilt: 0.0,
        }
    }
}