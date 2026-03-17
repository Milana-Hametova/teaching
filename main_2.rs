use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::time::Duration;
use chrono::Local;

fn main() {
    // Получаем хост устройства
    let host = cpal::default_host();

    let devices = host.default_input_device().unwrap();

    let mut _supported_configs_range = devices.supported_output_configs()
    .expect("error while querying configs");

    // Запрашиваем поддерживаемые конфигурации для устройства
    let mut supported_configs_range = match devices.supported_input_configs() {
        Ok(configs) => configs,
        Err(e) => {
            println!("Ошибка при запросе поддерживаемых конфигураций: {}", e);
            return;  // Выходим, если ошибка
        }
    };

    // Берём первую конфигурацию (можно настроить выбор)
    let supported_config = match supported_configs_range.next() {
        Some(config) => config.with_max_sample_rate(),
        None => {
            println!("Нет поддерживаемых конфигураций!");
            return;  // Выходим, если нет поддерживаемых конфигураций
        }
    };

    // Строим поток ввода с выбранной конфигурацией
    let stream_result = devices.build_input_stream(
        &supported_config.into(),
        move |data: &[i16], _: &cpal::InputCallbackInfo| {
            // Проверяем, что мы получаем данные
            if data.is_empty() {
                println!("[{}] Данные не получены!", Local::now().format("%Y-%m-%d %H:%M:%S"));
            } else {
                let current_time = Local::now(); // Текущее время
                let formatted_time = current_time.format("%Y-%m-%d %H:%M:%S").to_string(); // Форматируем время

                // Пример обработки данных потока
                for sample in data.iter() {
                    println!("[{}] Сэмпл: {}", formatted_time, sample); // Выводим сэмпл и текущее время
                }
            }
        },
        move |err| {
            // Обработка ошибок в потоке
            println!("Ошибка в потоке: {}", err);
        },
        Some(Duration::from_secs(1)), // Таймаут 1 секунда
    );
    // Проверка на успешность создания потока
    match stream_result {
        Ok(stream) => {
            println!("Поток успешно создан!");
            // Запускаем поток
            if let Err(e) = stream.play() {
                println!("Ошибка при запуске потока: {}", e);
            }

            // Делаем основной поток "ожидающим", чтобы программа не завершилась сразу
            // Просто спим на 60 секунд или долгое время
            std::thread::sleep(Duration::from_secs(60));  // Можно заменить на более долгий таймаут
        }
        Err(e) => {
            println!("Ошибка при создании потока: {}", e);
        }
    }
}