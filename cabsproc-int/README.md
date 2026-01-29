# Transitional cabsproc development repository

This is a fork of the original Rust based AcquiTools repository that had
been under constant use and development since the initial C-to-Rust
migration of AcquiTools back in 2015. From 2016 until 2024, The initial
development of the Carngegie Analog Broadband Seismograph (CABS) processing
software cabsproc took place within the original AcquiTools repository.
However, as the original repository had accumulated a tremendous amount of
cruft, it seemed beneficial to extract only the CABS related parts of it
into this fresh fork, so that recent work on improving cabsproc can be easier
focused on the parts that matter.

This repository only contains code for two Rust crates:

* cabs - the code for the binary cabsproc, in part as a supporting library.
* acqui - a stripped-down version of the AcquiTools code as need to compile cabs.

Note, that the stripped down version of the acqui crate included inside this
repository still contains some unneccessary or outdated stuff. A separate
effort to refactor the acqui crate was started independently about a year earlier,
but that version is currently not in a state to be used by the cabs crate.
There is hope that the refactored version of acqui can replace the version
included in this repository in the near future; hence, the acqui crate included
here should be considered transitional and any edits should be avoided or kept
to a minimum.

# Compilation instructions

This code requires the Rust compiler, which can be installed following instructions
found here: https://www.rust-lang.org/
The standard installation of Rust includes the build tool `cargo` which acts somewhat
similar to `make` and should be used for all compilation tasks instead of invoking
the compiler directly. Useful cargo commands:

* cargo update        - Downloads updated versions of any 3rd party dependencies
* cargo clean         - Similar to `make clean`.
* cargo build         - Compiles. Add the option --release to turn on optimizations.
* cargo test          - Compiles test functions, and automatically runs them.

The commands `cargo update` and `cargo clean` should be rarely needed.

The output of `cargo build`, including the main binary named `cabsproc` can be found
in a directory named `target/debug` or `target/release`, depending on which optimization
level was chosen.

The command `cargo test` will only compile functions throughout the codebase that are
marked up with a `#[test]` attribute, turning each of them into a small binary which are
subseqeuntly automatically executed, thus allowing for easy unit testing.

Turning on optimization has a huge impact on performace, but can make error messages
less detailed. It is recommended to turn on optimization and to redirect any console
output to a log file whenever processing entire tapes, as it can make a difference
between hours and minutes.

# Running cabsproc

Run `cabsproc --help` to get some (at this point rather minimal) usage instructions.

TODO: More documentation on the actual tool... currently spread across multiple files.

