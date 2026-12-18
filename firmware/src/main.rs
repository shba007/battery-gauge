use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::adc::oneshot::{config::AdcChannelConfig, AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::http::server::ws::EspHttpWsConnection;
use esp_idf_svc::http::server::{Configuration as HttpConfig, EspHttpServer};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::EspError;
use esp_idf_svc::ws::FrameType;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

mod mdns;
mod ota;
mod store;
mod wifi;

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

/// Charge state derived from the level trend (the board has a single ADC input, no current sensor).
#[derive(Clone, Copy, PartialEq)]
enum State {
    Charging,
    Discharging,
    Low,
    Full,
    Empty,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Charging => "charging",
            State::Discharging => "discharging",
            State::Low => "low",
            State::Full => "full",
            State::Empty => "empty",
        }
    }
}

/// Samples kept for the trend: 40 x 500 ms = 20 s.
const TREND_SAMPLES: usize = 40;

fn classify(history: &VecDeque<i32>, pct: i32, previous: State) -> State {
    if pct >= 98 {
        return State::Full;
    }
    if pct <= 3 {
        return State::Empty;
    }
    let trend = history
        .back()
        .zip(history.front())
        .map(|(n, o)| n - o)
        .unwrap_or(0);
    let moving = if trend >= 1 {
        State::Charging
    } else if trend <= -1 {
        State::Discharging
    } else if matches!(previous, State::Charging | State::Discharging) {
        previous
    } else {
        State::Discharging
    };
    if moving == State::Discharging && pct <= 20 {
        State::Low
    } else {
        moving
    }
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Starting websocket battery monitor...");

    let peripherals = Peripherals::take().unwrap();
    let sysloop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();

    // Saved network, or the first-run setup portal (see wifi.rs); only returns once online.
    let _wifi = wifi::connect(peripherals.modem, sysloop, nvs).unwrap();

    let _mdns = mdns::start().unwrap();

    let adc = AdcDriver::new(peripherals.adc1).unwrap();

    let mut adc_pin =
        AdcChannelDriver::new(adc, peripherals.pins.gpio34, &AdcChannelConfig::new()).unwrap();

    let mut server = EspHttpServer::new(&HttpConfig {
        stack_size: 10240, // the OTA upload handler needs more than the 6 KB default
        ..Default::default()
    })
    .unwrap();
    ota::register(&mut server).unwrap();
    ota::mark_valid();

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
    let mut history: VecDeque<i32> = VecDeque::with_capacity(TREND_SAMPLES);
    let mut state = State::Discharging;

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

            if history.len() == TREND_SAMPLES {
                history.pop_front();
            }
            history.push_back(pct);
            state = classify(&history, pct, state);

            let json_resp = format!(
                "{{\"battery\": {}, \"state\": \"{}\"}}",
                pct,
                state.as_str()
            );

            for mut sender in senders {
                if let Err(e) = sender.send(FrameType::Text(false), json_resp.as_bytes()) {
                    log::warn!("Failed to push to session: {:?}", e);
                }
            }
        }
    }
}
