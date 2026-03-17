use std::thread;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use chrono::Local;

use cpal::{Device, SupportedStreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use vosk::{Model, Recognizer};

fn main() {

    let model_path = "/resources/vosk_models/vosk-model-small-ru-0.22";

    let model = Model::new(model_path).unwrap();
    let mut recognizer = Recognizer::new(&model, 16000.0).unwrap();

    recognizer.set_max_alternatives(10);
    recognizer.set_words(true);
    recognizer.set_partial_words(true);

    let host = cpal::default_host();
    let device = host.default_input_device();

    let default_device: Device = match device {
        Some(def_device) => {
            def_device // Устанавливаем устройство ввода по умолчанию
        }
        None => {
            println!("Нет доступных устройств ввода!");
            return; // Выходим, если нет устройств
        }
    };

    println!("Устройство ввода по умолчанию: {}", default_device.name().unwrap());

    let mut supported_configs_range = default_device.supported_input_configs()
        .expect("error while querying configs");

    let supported_config = supported_configs_range.next()
        .expect("no supported config?!")
        .with_max_sample_rate();

    // Строим поток ввода с выбранной конфигурацией

    let handle = thread::spawn(move || {

        record_full_packet(default_device, supported_config)

    });

    let record_all_answer = handle.join().unwrap(); //i16

    println!("Запись завершена! Результат: {:?}", record_all_answer);

    for sample in record_all_answer.chunks(100) {
        recognizer.accept_waveform(sample);
        println!("{:#?}", recognizer.partial_result());
    }

    println!("{:#?}", recognizer.final_result().multiple().unwrap());
}

fn record_full_packet(default_device: Device, supported_config: SupportedStreamConfig) -> Vec<i16> {

    let recorded_data = Arc::new(Mutex::new(Vec::<i16>::new()));
    let recorded_data_clone = recorded_data.clone();

    let stream_result = default_device.build_input_stream(
        &supported_config.into(),
        move |data: &[i16], _: &cpal::InputCallbackInfo| {

            if data.is_empty() {
                println!("[{}] Данные не получены!", Local::now().format("%Y-%m-%d %H:%M:%S"));
                return;
            }

            let current_time = Local::now();
            let formatted_time = current_time.format("%Y-%m-%d %H:%M:%S");

            let mut buffer = recorded_data_clone.lock().unwrap();

            for sample in data.iter() {
                buffer.push(*sample as i16);

                println!("[{}] Сэмпл: {}", formatted_time, sample);
            }
        },
        move |err| {
            println!("Ошибка в потоке: {}", err);
        },
        None,
    );

    match stream_result {
        Ok(stream) => {
            println!("Поток успешно создан!");

            if let Err(e) = stream.play() {
                println!("Ошибка при запуске потока: {}", e);
            }

            std::thread::sleep(Duration::from_secs(10));
        }

        Err(e) => {
            println!("Ошибка при создании потока: {}", e);
        }
    }

    let result = recorded_data.lock().unwrap().clone();

    result
}