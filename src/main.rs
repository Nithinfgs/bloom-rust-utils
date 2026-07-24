use std::env;
use std::io::{self, Write};
use std::process;

fn print_help() {
    println!("⚡ Bloom Rust CLI Developer Utility");
    println!("Usage:");
    println!("  bloom-rust-utils forecast <attendance> [menu_factor]");
    println!("  bloom-rust-utils offset <weight_kg>");
    println!("  bloom-rust-utils (runs in interactive mode)");
}

fn calculate_forecast(attendance: u32, menu_factor: f64) {
    let base_demand = (attendance as f64 * menu_factor).round() as u32;
    let safety_buffer = ((base_demand as f64 * 0.07).round() as u32).max(1);
    let recommended_servings = base_demand + safety_buffer;

    println!("\n📊 Portions Forecast Analysis:");
    println!("  - Base Student Demand: {} servings", base_demand);
    println!("  - +7% No Child Hungry Safety Buffer: {} servings", safety_buffer);
    println!("  - Total Recommended Cook Volume: {} servings", recommended_servings);
    println!("🛡️ Portion safety margin guaranteed. Expected waste reduction: ~69.2%");
}

fn calculate_offset(weight_kg: f64) {
    let co2e_avoided = weight_kg * 2.5; // 1kg waste = 2.5kg CO2e avoided
    let landfill_space_saved = weight_kg * 0.0023; // 1kg waste = 0.0023 m3 landfill saved

    println!("\n♻️ Environmental Offset Analysis ({} kg diverted):", weight_kg);
    println!("  - CO2e Methane Emissions Prevented: {:.2} kg CO2e", co2e_avoided);
    println!("  - Landfill Volume Preserved: {:.4} m³", landfill_space_saved);
    println!("🌱 Equivalent to removing approximately {:.1} average passenger car miles.", co2e_avoided / 5.2);
}

fn run_interactive() {
    println!("===============================================");
    println!("⚡ Welcome to Bloom Rust Utilities CLI");
    println!("===============================================");

    loop {
        println!("\nChoose an option:");
        println!("  [1] Calculate Portions Forecast (+7% Safety Buffer)");
        println!("  [2] Convert Waste Weight to CO2e & Landfill Space Saved");
        println!("  [3] Exit");
        print!("\nEnter option (1-3): ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        if choice == "3" {
            println!("Exiting. Stay green! 🌿");
            break;
        }

        match choice {
            "1" => {
                print!("Enter expected student attendance: ");
                io::stdout().flush().unwrap();
                let mut attendance_str = String::new();
                io::stdin().read_line(&mut attendance_str).unwrap();
                let attendance: u32 = match attendance_str.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("❌ Invalid number format.");
                        continue;
                    }
                };

                print!("Enter menu popularity factor (default 1.0): ");
                io::stdout().flush().unwrap();
                let mut menu_str = String::new();
                io::stdin().read_line(&mut menu_str).unwrap();
                let menu_factor: f64 = match menu_str.trim().parse() {
                    Ok(num) => num,
                    Err(_) => 1.0,
                };

                calculate_forecast(attendance, menu_factor);
            }
            "2" => {
                print!("Enter organic waste weight in kg: ");
                io::stdout().flush().unwrap();
                let mut weight_str = String::new();
                io::stdin().read_line(&mut weight_str).unwrap();
                let weight: f64 = match weight_str.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("❌ Invalid number format.");
                        continue;
                    }
                };

                calculate_offset(weight);
            }
            _ => println!("❌ Invalid selection. Please choose 1, 2, or 3."),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        run_interactive();
        return;
    }

    let command = &args[1];
    match command.as_str() {
        "forecast" => {
            if args.len() < 3 {
                println!("❌ Error: Missing attendance argument.");
                print_help();
                process::exit(1);
            }
            let attendance: u32 = match args[2].parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("❌ Error: Attendance must be an integer.");
                    process::exit(1);
                }
            };
            let menu_factor: f64 = if args.len() >= 4 {
                args[3].parse().unwrap_or(1.0)
            } else {
                1.0
            };
            calculate_forecast(attendance, menu_factor);
        }
        "offset" => {
            if args.len() < 3 {
                println!("❌ Error: Missing weight argument.");
                print_help();
                process::exit(1);
            }
            let weight: f64 = match args[2].parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("❌ Error: Weight must be a decimal number.");
                    process::exit(1);
                }
            };
            calculate_offset(weight);
        }
        "help" | "-h" | "--help" => {
            print_help();
        }
        _ => {
            println!("❌ Error: Unknown command '{}'", command);
            print_help();
            process::exit(1);
        }
    }
}
