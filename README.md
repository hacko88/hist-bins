# hist-bins

Text histogram builder for integer samples. The tool reads whitespace-separated
integers, splits the observed range into equal-width bins, and prints a bar
chart scaled to the tallest bucket.

cargo run -- nums.txt --bins 10

Input such as `4 8 15 16 23 42` produces one header line and one line per bin,
each showing the bin edges, the count, and a `#` bar. Pass `--width` to change
the longest bar; the default is 40 characters.

Build and test with:

cargo test
