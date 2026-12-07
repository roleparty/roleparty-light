#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::rmt::Rmt;
use esp_hal::time::Duration;
use esp_hal::time::Instant;
use esp_hal::time::Rate;
use esp_hal_smartled::RmtSmartLeds;
use esp_hal_smartled::buffer_size;
use esp_hal_smartled::color_order;
use smart_leds::RGB8;
use smart_leds::SmartLedsWrite;
use smart_leds::brightness;
use smart_leds::colors::BLACK;
use smart_leds::gamma;
use smart_leds::hsv::Hsv;
use smart_leds::hsv::hsv2rgb;

esp_bootloader_esp_idf::esp_app_desc!();

const LED_COUNT: usize = 17;
const TAIL_LENGTH: usize = 4;

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let freq = Rate::from_mhz(80);

    let mut led_strip = {
        let rmt = Rmt::new(peripherals.RMT, freq).expect("Failed to initialize RMT");
        RmtSmartLeds::<{ buffer_size::<RGB8>(LED_COUNT) }, _, RGB8, color_order::Grb>::new_with_memsize(
            esp_hal_smartled::WS2812_TIMING,
            rmt.channel0,
            peripherals.GPIO16,
            2,
            freq,
        )
        .unwrap()
    };

    let mut position = 0;
    let mut leds = [BLACK; LED_COUNT];

    loop {
        for (index, color) in leds.iter_mut().enumerate() {
            let distance = (position + LED_COUNT - index) % LED_COUNT;
            *color = if distance < TAIL_LENGTH {
                let value = 255 * (TAIL_LENGTH - distance) / TAIL_LENGTH;
                hsv2rgb(Hsv { hue: 0, sat: 0, val: value as u8 })
            } else {
                BLACK
            };
        }

        led_strip.write(brightness(gamma(leds.iter().copied()), 10)).unwrap();

        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(50) {}

        position = (position + 1) % LED_COUNT;
    }
}
