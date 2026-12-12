#![no_std]
#![no_main]

use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let mut led1 = pins.d2.into_output();
    let mut led2 = pins.d3.into_output();
    let mut led3 = pins.d4.into_output();

    let button1 = pins.d8.into_pull_up_input();
    let button2 = pins.d9.into_pull_up_input();
    let button3 = pins.d10.into_pull_up_input();

    let mut zoomer = pins.d12.into_output();
    let _ = zoomer.set_low();

    let mut led_on = [false; 3];
    let mut prev_pressed = [false; 3];

    loop {
        let pressed = [
            button1.is_low(),
            button2.is_low(),
            button3.is_low(),
        ];

        for i in 0..3 {
            if pressed[i] && !prev_pressed[i] {
                led_on[i] = !led_on[i];
                let _ = zoomer.set_high();
                arduino_hal::delay_ms(80);
                let _ = zoomer.set_low();
            }
            prev_pressed[i] = pressed[i];
        }

        if led_on[0] {
            let _ = led1.set_high();
        } else {
            let _ = led1.set_low();
        }

        if led_on[1] {
            let _ = led2.set_high();
        } else {
            let _ = led2.set_low();
        }

        if led_on[2] {
            let _ = led3.set_high();
        } else {
            let _ = led3.set_low();
        }

        arduino_hal::delay_ms(20);
    }
}