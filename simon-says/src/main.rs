#![no_std]
#![no_main]

use panic_halt as _;

const MAX_ROUNDS: usize = 32;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // thermometer
    let mut adc = arduino_hal::Adc::new(dp.ADC, Default::default());
    let temp_pin = pins.a0.into_analog_input(&mut adc);

    let mut led1 = pins.d2.into_output();
    let mut led2 = pins.d3.into_output();
    let mut led3 = pins.d4.into_output();

    let button1 = pins.d8.into_pull_up_input();
    let button2 = pins.d9.into_pull_up_input();
    let button3 = pins.d10.into_pull_up_input();

    let mut zoomer = pins.d12.into_output();
    let _ = zoomer.set_low();

    let mut prev_pressed = [false; 3];

    let mut sequence = [0usize; MAX_ROUNDS];
    let mut round_len: usize = 1;

    let mut seed: u16 = 0x5A3C;
    let reading = temp_pin.analog_read(&mut adc);
    seed = seed.rotate_left(5) ^ reading;

    while (seed & 0b11) == 3 {
        seed = seed.wrapping_mul(25173).wrapping_add(13849);
    }

    sequence[0] = (seed & 0b11) as usize;

    loop {
        // 1. Playback
        for s in 0..round_len {
            let target = sequence[s];

            match target {
                0 => { let _ = led1.set_high(); }
                1 => { let _ = led2.set_high(); }
                _ => { let _ = led3.set_high(); }
            }

            let _ = zoomer.set_high();
            arduino_hal::delay_ms(300);

            let _ = zoomer.set_low();
            let _ = led1.set_low();
            let _ = led2.set_low();
            let _ = led3.set_low();
            arduino_hal::delay_ms(200);
        }

        // 2. Player input
        prev_pressed = [button1.is_low(), button2.is_low(), button3.is_low()];
        let mut step: usize = 0;
        let mut failed = false;

        while step < round_len && !failed {
            let pressed = [
                button1.is_low(),
                button2.is_low(),
                button3.is_low(),
            ];

            for i in 0..3 {
                if pressed[i] && !prev_pressed[i] {
                    match i {
                        0 => { let _ = led1.set_high(); }
                        1 => { let _ = led2.set_high(); }
                        _ => { let _ = led3.set_high(); }
                    }
                    let _ = zoomer.set_high();
                    arduino_hal::delay_ms(80);
                    let _ = zoomer.set_low();
                    let _ = led1.set_low();
                    let _ = led2.set_low();
                    let _ = led3.set_low();

                    if i == sequence[step] {
                        step += 1;
                    } else {
                        failed = true;
                        break;
                    }
                }
            }

            prev_pressed = pressed;
            arduino_hal::delay_ms(20);
        }
        
        if failed {
            let _ = zoomer.set_high();
            arduino_hal::delay_ms(400);
            let _ = zoomer.set_low();
            arduino_hal::delay_ms(500);

            round_len = 1;
            let reading = temp_pin.analog_read(&mut adc);
            seed = seed.rotate_left(5) ^ reading;
            while (seed & 0b11) == 3 {
                seed = seed.wrapping_mul(25173).wrapping_add(13849);
            }
            sequence[0] = (seed & 0b11) as usize;
        } else {
            arduino_hal::delay_ms(300);
            if round_len < MAX_ROUNDS {
                let reading = temp_pin.analog_read(&mut adc);
                seed = seed.rotate_left(5) ^ reading;
                while (seed & 0b11) == 3 {
                    seed = seed.wrapping_mul(25173).wrapping_add(13849);
                }
                sequence[round_len] = (seed & 0b11) as usize;
                round_len += 1;
            } else {
                round_len = 1;
                let reading = temp_pin.analog_read(&mut adc);
                seed = seed.rotate_left(5) ^ reading;
                while (seed & 0b11) == 3 {
                    seed = seed.wrapping_mul(25173).wrapping_add(13849);
                }
                sequence[0] = (seed & 0b11) as usize;
            }
        }
    }
}