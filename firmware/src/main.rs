use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::adc::oneshot::{config::AdcChannelConfig, AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::http::server::ws::EspHttpWsConnection;
use esp_idf_svc::http::server::{Configuration as HttpConfig, EspHttpServer};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::EspError;
use esp_idf_svc::wifi::{BlockingWifi, ClientConfiguration, Configuration as WifiConfig, EspWifi};
use esp_idf_svc::ws::FrameType;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

mod secrets;

pub struct Smoother {
    current: Option<f32>,
    alpha: f32,
}

impl Smoother {
    pub fn new(alpha: f32) -> Self {
        Self {
            current: None,
            alpha: alpha.clamp(0.0, 1.0),
        }
    }

    pub fn add(&mut self, new_value: f32) -> f32 {
        match self.current {
            Some(last_value) => {
                let smoothed = (self.alpha * new_value) + ((1.0 - self.alpha) * last_value);
                self.current = Some(smoothed);
                smoothed
            }
            None => {
                self.current = Some(new_value);
                new_value
            }
        }
    }
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Starting websocket battery monitor...");

    let peripherals = Peripherals::take().unwrap();
    let sysloop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();

    log::info!("Configuring Wi-Fi...");
    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sysloop.clone(), Some(nvs)).unwrap(),
        sysloop,
    )
    .unwrap();

    let wifi_config = WifiConfig::Client(ClientConfiguration {
        ssid: secrets::WIFI_SSID.try_into().unwrap(),
        password: secrets::WIFI_PASS.try_into().unwrap(),
        ..Default::default()
    });

    wifi.set_configuration(&wifi_config).unwrap();
    wifi.start().unwrap();
    wifi.connect().unwrap();

    match wifi.wait_netif_up() {
        Ok(_) => log::info!("Wi-Fi connected successfully!"),
        Err(e) => {
            log::error!("Failed to get an IP address! Error: {:?}", e);
            loop {
                FreeRtos::delay_ms(10000);
            }
        }
    }

    let adc = AdcDriver::new(peripherals.adc1).unwrap();

    let mut adc_pin =
        AdcChannelDriver::new(adc, peripherals.pins.gpio34, &AdcChannelConfig::new()).unwrap();

    let mut server = EspHttpServer::new(&HttpConfig::default()).unwrap();

    let active_sessions = Arc::new(Mutex::new(HashMap::new()));
    let sessions_clone = active_sessions.clone();

    server
        .ws_handler(
            "/ws",
            None,
            move |ws: &mut EspHttpWsConnection| -> Result<(), EspError> {
                if ws.is_new() {
                    let session = ws.session();
                    log::info!("Client connected! Session ID: {}", session);

                    let sender = ws.create_detached_sender().unwrap();
                    sessions_clone.lock().unwrap().insert(session, sender);
                } else if ws.is_closed() {
                    let session = ws.session();
                    log::info!("Client disconnected! Session ID: {}", session);
                    sessions_clone.lock().unwrap().remove(&session);
                } else {
                    let mut buf = [0_u8; 128];
                    let _ = ws.recv(&mut buf);
                }

                Ok(())
            },
        )
        .unwrap();

    log::info!("========================================");
    log::info!("WebSocket Battery Monitor Running!");
    log::info!("========================================");

    let mut battery_smoother = Smoother::new(0.3);

    loop {
        FreeRtos::delay_ms(500);

        let senders: Vec<_> = {
            let sessions = active_sessions.lock().unwrap();
            sessions.values().cloned().collect()
        };

        if !senders.is_empty() {
            let raw_val = adc_pin.read().unwrap_or(0) as f32;

            let smoothed_raw = battery_smoother.add(raw_val);

            let min_raw = 430_f32;
            let max_raw = 600_f32;

            let mut pct = ((smoothed_raw - min_raw) / (max_raw - min_raw) * 100.0) as i32;
            pct = pct.clamp(0, 100);

            log::info!(
                "Battery Percentage {} - Smoothed {} - Raw {}",
                pct,
                smoothed_raw,
                raw_val
            );

            let json_resp = format!("{{\"battery\": {}}}", pct);

            for mut sender in senders {
                if let Err(e) = sender.send(FrameType::Text(false), json_resp.as_bytes()) {
                    log::warn!("Failed to push to session: {:?}", e);
                }
            }
        }
    }
}
