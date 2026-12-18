# Binary Golay code C<sub>23</sub>

## Runs a binary Golay code C<sub>23</sub> encoder, noisy channel, and decoder.

### Compilation
The executable file can be compiled using:
```cmd
cargo build --release
```
having cargo installed.

### Usage

On windows machines:

open a terminal in the folder with `golay-code.exe` and run:
```cmd
golay-code.exe --mode <MODE> --seed <NUMBER>
```

### Options

* `--mode <MODE>` — choose what to send:
  * `bits` — send a single 12-bit binary message (e.g. `101100110101`).
  * `text` — send a line of text.
  * `image` — send a **24-bit uncompressed BMP** image (saves and opens both uncorrected and error-corrected BMPs).
* `--seed <NUMBER>` — optional number to reproduce the exact same random channel errors.
