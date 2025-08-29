use device_query::{DeviceQuery, DeviceState, Keycode};
use enigo::*;
use std::{thread, time::Duration};

fn main() {
    let device_state = DeviceState::new();
    let mut enigo = Enigo::new();

    // список клавиш для спама
    let keys: Vec<Keycode> = vec![
        Keycode::Key1, Keycode::Key2, Keycode::Key3, Keycode::Key4,
        Keycode::E, Keycode::R, Keycode::X, Keycode::B,
        Keycode::Q, Keycode::G, Keycode::C, Keycode::T,
        Keycode::F, Keycode::Key5, Keycode::Key6,
        Keycode::Z, Keycode::V,
    ];

    let mut active_key: Option<Keycode> = None;
    let mut ignore_keys = false; // жесткий тумблер (0)
    let mut last_pressed: Option<Keycode> = None;

    loop {
        let pressed = device_state.get_keys();

        // проверяем тумблеры
        if pressed.contains(&Keycode::Key0) && last_pressed != Some(Keycode::Key0) {
            ignore_keys = !ignore_keys;
            active_key = None;
            println!("Hard toggle: {}", if ignore_keys { "OFF" } else { "ON" });
        }

        if pressed.contains(&Keycode::Grave) && last_pressed != Some(Keycode::Grave) {
            active_key = None;
            println!("Soft toggle: pause");
        }

        if pressed.contains(&Keycode::LShift) && last_pressed != Some(Keycode::LShift) {
            active_key = None;
            println!("Soft toggle: pause (Shift)");
        }

        // если тумблер не выключен
        if !ignore_keys {
            // проверяем клавиши для спама
            for &k in &keys {
                if pressed.contains(&k) && last_pressed != Some(k) {
                    active_key = Some(k);
                    println!("Now spamming: {:?}", k);
                }
            }
        }

        // если выбрана активная клавиша — спамим её
        if let Some(k) = active_key {
            // отправляем символ через Enigo
            enigo.key_click(to_enigo_key(k));
            thread::sleep(Duration::from_millis(10)); // скорость спама (10мс = 100 нажатий/сек)
        } else {
            thread::sleep(Duration::from_millis(20)); // чуть меньше грузим CPU
        }

        // запоминаем последнюю нажатую клавишу (чтобы ловить "нажатие", а не удержание)
        last_pressed = pressed.first().copied();
    }
}

/// Преобразование Keycode из device_query в Key из enigo
/// Преобразование Keycode из device_query в Key из enigo
fn to_enigo_key(k: Keycode) -> enigo::Key {
    match k {
        Keycode::Key1 => enigo::Key::Raw(18), // верхний ряд
        Keycode::Key2 => enigo::Key::Raw(19),
        Keycode::Key3 => enigo::Key::Raw(20),
        Keycode::Key4 => enigo::Key::Raw(21),
        Keycode::Key5 => enigo::Key::Raw(23),
        Keycode::Key6 => enigo::Key::Raw(22),

        Keycode::E    => enigo::Key::Raw(14),
        Keycode::R    => enigo::Key::Raw(15),
        Keycode::X    => enigo::Key::Raw(7),
        Keycode::B    => enigo::Key::Raw(11),
        Keycode::Q    => enigo::Key::Raw(12),
        Keycode::G    => enigo::Key::Raw(5),
        Keycode::C    => enigo::Key::Raw(8),
        Keycode::T    => enigo::Key::Raw(17),
        Keycode::F    => enigo::Key::Raw(3),
        Keycode::Z    => enigo::Key::Raw(6),
        Keycode::V    => enigo::Key::Raw(9),

        _ => enigo::Key::Raw(49), // fallback → это пробел
    }
}

