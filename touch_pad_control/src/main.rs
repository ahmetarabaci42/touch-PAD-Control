use evdev::{Device, EventType};
use std::process::Command;
use std::time::{Duration, Instant};
use tokio::time::sleep;

struct TouchPadController {
    tap_count: u32,
    last_tap_time: Instant,
    tap_threshold: Duration,
    tap_timeout: Duration,
}

impl TouchPadController {
    fn new() -> Self {
        Self {
            tap_count: 0,
            last_tap_time: Instant::now(),
            tap_threshold: Duration::from_millis(100),
            tap_timeout: Duration::from_millis(200),
        }
    }

    fn handle_tap(&mut self) -> bool {
        let now = Instant::now();
        
        // Eğer son tap'tan çok uzun süre geçtiyse, sayacı sıfırla
        if now.duration_since(self.last_tap_time) > self.tap_timeout {
            self.tap_count = 0;
            println!("Tap sayacı sıfırlandı (timeout)");
        }
        
        if now.duration_since(self.last_tap_time) < Duration::from_millis(100) {
            return false;
        }
        
        self.tap_count += 1;
        self.last_tap_time = now;
        
        println!("Tap sayısı: {}", self.tap_count);
        
        if self.tap_count >= 4 {
            self.tap_count = 0;
            return true;
        }
        
        false
    }

    fn reset_if_timeout(&mut self) {
        let now = Instant::now();
        if now.duration_since(self.last_tap_time) > self.tap_timeout {
            self.tap_count = 0;
        }
    }
}

async fn open_vscode() {
    println!("VS Code açılıyor...");
    let result = Command::new("sudo")
        .arg("-u")
        .arg("SUDO_USER")  // Kullanıcı adınızı buraya yazın
        .arg("code")
        .arg(".")
        .spawn();
    
    match result {
        Ok(mut child) => {
            match child.wait() {
                Ok(status) => println!("VS Code açıldı, çıkış kodu: {:?}", status),
                Err(e) => eprintln!("VS Code beklenirken hata: {}", e),
            }
        }
        Err(e) => eprintln!("VS Code açılamadı: {}. 'code' komutunun PATH'te olduğundan emin olun.", e),
    }
}

fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

async fn main_loop() {
    // Touch pad cihazını bul
    let mut touchpad_device = None;

    for i in 0..32 {
        let path = format!("/dev/input/event{}", i);
        if let Ok(d) = Device::open(&path) {
            if d.supported_events().contains(EventType::KEY) {
                if let Some(name) = d.name() {
                    println!("Cihaz bulundu: {} - Name: {}", path, name);
                    // Touch pad'i bul
                    if name.to_lowercase().contains("touchpad") {
                        println!("Touch pad bulundu: {}", path);
                        touchpad_device = Some((path, d));
                        break;
                    }
                }
            }
        }
    }

    let (path, mut device) = touchpad_device.expect("Touch pad cihazı bulunamadı!");
    let mut controller = TouchPadController::new();
    
    println!("Cihaz kullanılıyor: {}", path);
    println!("Touch pad dinleniyor... 4 kere ardı ardına tıklayın VS Code'u açmak için");
    
    loop {
        controller.reset_if_timeout();
        
        for event in device.fetch_events().unwrap() {
            if event.event_type() == EventType::KEY {
                // Sadece BTN_TOUCH (330) event'ini dinle
                if event.code() == 330 && event.value() == 1 {
                    println!("Touch algılandı: Code={}, Value={}", event.code(), event.value());
                    if controller.handle_tap() {
                        open_vscode().await;
                    }
                }
            }
        }
        
        sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::main]
async fn main() {
    if !is_root() {
        eprintln!("Bu program root yetkisi ile çalıştırılmalıdır!");
        eprintln!("Kullanım: sudo ./target/debug/touch_pad_control");
        std::process::exit(1);
    }
    
    main_loop().await;
}