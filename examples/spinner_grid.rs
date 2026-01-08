use code_spinner::{find_spinner_by_name, frame_at_time, spinner_names};
use std::io::{self, Write};
use std::time::{Duration, Instant};

fn main() {
    let names = spinner_names();
    let cols = 4;

    println!("\x1b[2J\x1b[H"); // Clear screen
    println!("Spinner Grid - {} spinners\n", names.len());
    println!("Press Ctrl+C to exit\n");

    // Build spinner data with max width calculation per column
    let spinners: Vec<_> = names
        .iter()
        .filter_map(|name| find_spinner_by_name(name))
        .collect();

    // Calculate the max frame width across all spinners
    let max_frame_width = spinners
        .iter()
        .flat_map(|s| s.frames.iter())
        .map(|f| f.chars().count())
        .max()
        .unwrap_or(1);

    let col_width = max_frame_width + 20; // Frame + label space

    let start = Instant::now();

    loop {
        let now_ms = start.elapsed().as_millis();

        // Move cursor to top-left after header
        print!("\x1b[4;1H");

        for (i, spinner) in spinners.iter().enumerate() {
            let frame = frame_at_time(spinner, now_ms);

            // Pad frame to max width
            let frame_padded = format!("{:width$}", frame, width = max_frame_width);

            // Truncate label if too long
            let label: String = spinner.label.chars().take(14).collect();
            let cell = format!("{} {:14}", frame_padded, label);

            print!("{:width$}", cell, width = col_width);

            if (i + 1) % cols == 0 {
                println!();
            }
        }

        // Fill remaining cells if last row incomplete
        let remainder = spinners.len() % cols;
        if remainder != 0 {
            println!();
        }

        io::stdout().flush().unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
}
