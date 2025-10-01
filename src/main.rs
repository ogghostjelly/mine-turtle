use std::{
    io::{self, Write},
    time::Instant,
};

use num::Number;
use ring_buf::RingBuffer;
use sum_set::SumSet;

mod num;
mod ring_buf;
mod sum_set;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get and parse the input.
    let mut input = include_str!("../challenge_input.txt").lines().map(|x| {
        x.parse::<Number>()
            .expect("line in input should be a number")
    });

    // Create a circular buffer with the first 100 elements.
    let mut buf = RingBuffer::<Number, 100>::take_from_iter(&mut input)
        .expect("input should contain at least 100 numbers");

    // Create the set of sums.
    let mut set_of_sums = SumSet::new();

    // Insert the permutations of the first 100 elements into the set.
    for i in 0..buf.len() {
        for j in (i + 1)..buf.len() {
            set_of_sums.insert(buf[i], buf[j]);
        }
    }

    let mut stdout = io::stdout().lock();
    writeln!(stdout, "Calculating...")?;

    let start = Instant::now();

    for n in input {
        // Check if the number is safe
        let is_safe = set_of_sums.contains(&n);

        // Verify that the answer is correct in debug mode.
        #[cfg(debug_assertions)]
        sanity_check(n, is_safe, &buf);

        if is_safe {
            writeln!(stdout, "{n} is safe")?;
        } else {
            writeln!(stdout, "{n}")?;
        }

        // Remove the old number from the set of sums and insert the new one.
        for i in 1..buf.len() {
            let was_removed = set_of_sums.remove(buf[0], buf[i]);
            debug_assert!(
                was_removed,
                "{} + {} was never added to the buffer",
                buf[0], buf[i]
            );
            set_of_sums.insert(buf[i], n);
        }

        // Push the new number onto the buffer,
        // removing the old one.
        buf.push_back(n);
    }

    writeln!(stdout, "Finished in {:?}", Instant::now() - start)?;
    #[cfg(debug_assertions)]
    writeln!(
        stdout,
        "\x1b[33mwarning!\x1b[0m you are in debug mode.\nthere are some debug assertions in this project that affect performance.\ntry running in release with `cargo run --release`."
    )?;

    Ok(())
}

fn sanity_check<const N: usize>(n: Number, is_safe: bool, buf: &RingBuffer<Number, N>) {
    for i in 0..buf.len() {
        for j in (i + 1)..buf.len() {
            if (buf[i] + buf[j]) == n {
                assert!(
                    is_safe,
                    "found match {} + {} for {} but got false",
                    buf[i], buf[j], n
                );
                return;
            }
        }
    }
    assert!(!is_safe, "expected no matches for {n} but got true");
}
