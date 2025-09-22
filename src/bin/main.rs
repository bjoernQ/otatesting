#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use esp_backtrace as _;
use esp_bootloader_esp_idf::partitions::DataPartitionSubType;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_println::println;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

const TITLE: &str = env!("TITLE");

#[main]
fn main() -> ! {
    // generator version: 0.5.0

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    println!("{}", TITLE);
    println!();

    let mut storage = esp_storage::FlashStorage::new();

    let mut buffer = [0u8; esp_bootloader_esp_idf::partitions::PARTITION_TABLE_MAX_LEN];
    let pt = esp_bootloader_esp_idf::partitions::read_partition_table(&mut storage, &mut buffer)
        .unwrap();

    // List all partitions - this is just FYI
    for i in 0..pt.len() {
        println!("{:?}", pt.get_partition(i));
    }

    println!("Currently booted partition {:?}", pt.booted_partition());

    // Find the OTA-data partition and show the currently active partition
    let ota_part = pt
        .find_partition(esp_bootloader_esp_idf::partitions::PartitionType::Data(
            DataPartitionSubType::Ota,
        ))
        .unwrap()
        .unwrap();
    let mut ota_part = ota_part.as_embedded_storage(&mut storage);
    println!("Found ota data");

    let mut ota_mgr = esp_bootloader_esp_idf::ota::Ota::new(&mut ota_part, 16).unwrap();
    let current = ota_mgr.current_app_partition().unwrap();
    println!(
        "current image state {:?} (only relevant if the bootloader was built with auto-rollback support)",
        ota_mgr.current_ota_state()
    );
    println!("current {:?}", current);

    let mut uart0 = esp_hal::uart::Uart::new(peripherals.UART0, esp_hal::uart::Config::default())
        .unwrap()
        .with_rx(peripherals.GPIO17);

    let mut got_first_digit = false;
    let mut ota = 0;
    loop {
        let mut buf = [0u8; 1];
        let x = uart0.read(&mut buf).unwrap();
        if x == 1 {
            let c = buf[0] as char;

            if c.is_ascii_digit() {
                if !got_first_digit {
                    ota = c.to_digit(10).unwrap() * 10;
                    got_first_digit = true;
                } else {
                    ota += c.to_digit(10).unwrap();
                    println!("setting OTA {ota}");

                    let app = match ota {
                        0 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota0,
                        1 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota1,
                        2 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota2,
                        3 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota3,
                        4 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota4,
                        5 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota5,
                        6 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota6,
                        7 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota7,
                        8 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota8,
                        9 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota9,
                        10 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota10,
                        11 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota11,
                        12 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota12,
                        13 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota13,
                        14 => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota14,
                        _ => esp_bootloader_esp_idf::partitions::AppPartitionSubType::Ota15,
                    };
                    ota_mgr.set_current_app_partition(app).unwrap();

                    println!("Please reset to see if this worked.");
                }
            } else if c == 'f' {
                println!("setting OTA to firmware");
                ota_mgr
                    .set_current_app_partition(
                        esp_bootloader_esp_idf::partitions::AppPartitionSubType::Factory,
                    )
                    .unwrap();
                println!("Please reset to see if this worked.");
            }
        }
    }
}
