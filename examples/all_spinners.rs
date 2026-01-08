use code_spinner::{find_spinner_by_name, frame_at_time, spinner_names};
use std::io::{self, Write};
use std::time::{Duration, Instant};

fn main() {
    let names = spinner_names();

    println!("Showing {} spinners...\n", names.len());
    println!("Press Ctrl+C to exit\n");

    // Duration to show each spinner
    let show_duration = Duration::from_secs(2);

    for name in &names {
        if let Some(spinner) = find_spinner_by_name(name) {
            // Clear line and print spinner info
            print!("\x1b[2K\r");
            println!(
                "\x1b[1m{}\x1b[0m ({}ms, {} frames) - Group: {}",
                spinner.label,
                spinner.interval_ms,
                spinner.frames.len(),
                spinner.group
            );

            let start = Instant::now();
            while start.elapsed() < show_duration {
                let now_ms = start.elapsed().as_millis();
                let frame = frame_at_time(spinner, now_ms);

                // Print frame with padding for alignment
                print!("\x1b[2K\r  {} ", frame);
                io::stdout().flush().unwrap();

                std::thread::sleep(Duration::from_millis(spinner.interval_ms));
            }

            // Clear the spinner line and move to next
            print!("\x1b[2K\r");
        }
    }

    println!("\nDone! Showed {} spinners.", names.len());
}
