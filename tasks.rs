//! Háttérfeladatokat kezelő modul.
//! Külön szálakon aszinkron módon lekérdezik a memóriát (Redis) és figyeli az 
//! MQTT eseményeket anélkül, hogy blokkolnák a TUI kirajzolását.

use crate::state::AppState;
use crate::sys_info::{get_cpu_temp_celsius, get_disk_info_gb, get_ram_info_gb};
use futures::StreamExt;
use redis::{AsyncCommands, Client};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time;

/// Elindítja a periodikus adatgyűjtő feladatot (Polling).
/// Másodpercenként ötször (5Hz) frissíti a Redisből a telemetriát, és számolja ki a lokális vas adatait.
pub fn spawn_telemetry_poller(client: Client, state: Arc<Mutex<AppState>>) {
    tokio::spawn(async move {
        if let Ok(mut con) = client.get_multiplexed_async_connection().await {
            let mut interval = time::interval(Duration::from_millis(200)); 
            let mut tick_counter = 0;
            
            loop {
                interval.tick().await;
                
                tick_counter = (tick_counter + 1) % 5;
                if tick_counter == 0 {
                    // Másodpercenként 1x: Megújítjuk az élettartamot (Watchdog ping) a Python számára
                    let _: Result<(), _> = con.expire("state:tui_active", 5).await;
                }

                let mut st = state.lock().await;

                // --- REDIS ÁLLAPOTOK OLVASÁSA ---
                st.is_commissioned = con.get::<_, String>("state:is_commissioned").await.unwrap_or_else(|_| "false".to_string()) == "true";
                st.alarm_active = con.get::<_, String>("state:alarm_active").await.unwrap_or_else(|_| "false".to_string()) == "true";
                st.service_mode = con.get::<_, String>("state:service_mode").await.unwrap_or_else(|_| "false".to_string()) == "true";
                
                let raw_power = con.get::<_, String>("state:power_source").await.unwrap_or_else(|_| "ups".to_string()).to_lowercase();
                st.power_source = if raw_power == "ac" || raw_power == "battery" {
                    "battery".to_string()
                } else {
                    "ups".to_string()
                };

                st.battery_pct = con.get::<_, u16>("telemetry:battery_pct").await.unwrap_or(0);
                st.voltage = con.get::<_, f64>("telemetry:voltage").await.unwrap_or(0.0);
                st.ups_voltage = con.get::<_, f64>("telemetry:ups_voltage").await.unwrap_or(0.0);
                st.ups_capacity = con.get::<_, f64>("telemetry:ups_capacity").await.unwrap_or(0.0) as u16;
                st.signal_strength = con.get::<_, u16>("telemetry:signal_strength").await.unwrap_or(0);
                st.rssi = con.get::<_, i32>("telemetry:rssi").await.unwrap_or(-99);
                st.fan_pwm = con.get::<_, f64>("telemetry:fan_pwm").await.unwrap_or(0.0) as u16;
                st.light_pwm = con.get::<_, f64>("telemetry:light_pwm").await.unwrap_or(0.0) as u16;
                st.last_rotation_time = con.get::<_, String>("state:last_rotation_time").await.unwrap_or_else(|_| "ismeretlen".to_string());
                
                // --- SZENZOR ADATOK SZOFTVERES SIMÍTÁSA (EMA Szűrő) ---
                let current_temp = get_cpu_temp_celsius();
                if current_temp > 0.0 {
                    if st.cpu_temp <= 1.0 {
                        st.cpu_temp = current_temp; // Kezdeti érték beállítása
                    } else {
                        st.cpu_temp = (st.cpu_temp * 0.9) + (current_temp * 0.1); // 90% régi, 10% új
                    }
                }

                let target_tilt = con.get::<_, f64>("telemetry:tilt_angle").await.unwrap_or(0.0);
                st.tilt = (st.tilt * 0.8) + (target_tilt * 0.2); // 80% régi, 20% új
                
                // --- LOKÁLIS ERŐFORRÁS OLVASÁS ---
                let (ram_total, ram_used, ram_free) = get_ram_info_gb();
                st.ram_used = ram_used;
                st.ram_free = ram_free;
                st.ram_usage = if ram_total > 0.0 { (ram_used / ram_total) * 100.0 } else { 0.0 };
                
                let (d_total, d_used, d_free) = get_disk_info_gb();
                st.disk_total = d_total;
                st.disk_used = d_used;
                st.disk_free = d_free;
                st.disk_usage = if d_total > 0.0 { (d_used / d_total) * 100.0 } else { con.get::<_, f64>("telemetry:disk_usage").await.unwrap_or(0.0) };

                // --- DIAGRAM TÖRTÉNET GYŰJTÉSE ---
                let current_pct = st.battery_pct as u64;
                st.battery_history.push(current_pct);
                if st.battery_history.len() > 200 { st.battery_history.remove(0); }

                let draw_rssi = (st.rssi + 110).max(0) as u64;
                st.rssi_history.push(draw_rssi);
                if st.rssi_history.len() > 200 { st.rssi_history.remove(0); }
            }
        }
    });
}

/// Elindítja az eseményfigyelő (Pub/Sub) feladatot.
/// Azonnal reagál a Redis csatornákon beérkező üzenetekre (pl. MQTT logok, Riasztások)
/// és azokat a TUI naplójába fűzi.
pub fn spawn_event_subscriber(client: Client, state: Arc<Mutex<AppState>>) {
    tokio::spawn(async move {
        if let Ok(mut pubsub) = client.get_async_pubsub().await {
            // Feliratkozás az összes releváns rendszer és kommunikációs csatornára
            let _ = pubsub.subscribe("system_events").await;
            let _ = pubsub.subscribe("security_cmds").await;
            let _ = pubsub.psubscribe("trap/event/*").await;
            let _ = pubsub.subscribe("mqtt_responses").await;
            let _ = pubsub.subscribe("mqtt_events").await;

            let mut stream = pubsub.on_message();
            
            // Végtelen ciklusban várjuk a beérkező üzeneteket
            while let Some(msg) = stream.next().await {
                let payload: String = msg.get_payload().unwrap_or_default();
                let channel = msg.get_channel_name().to_string();
                let timestamp = chrono::Local::now().format("%H:%M:%S").to_string();
                
                let mut st = state.lock().await;
                
                let log_entry = format!("[{}] [{}] {}", timestamp, channel, payload);
                st.recent_events.push(log_entry);
                
                // A napló méretét kordában tartjuk (Max 50 bejegyzés)
                if st.recent_events.len() > 50 {
                    st.recent_events.remove(0);
                }
            }
        }
    });
}