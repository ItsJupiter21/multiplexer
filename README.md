# multiplexer

A Rust library for multiplexing signals in embedded systems.

## Description

This crate provides utilities for handling multiple input/output signals efficiently in resource-constrained embedded environments.

## Installation

```toml
[dependencies]
multiplexer = "0.1.0"
```

## Usage

```rust
use multiplexer::Multiplexer;

    let mut adc = Adc::new(p.ADC, Irqs, AdcConfig::default());

    let mut plex = Multiplex::new(p.PIN_19, p.PIN_18, p.PIN_17, p.PIN_16, p.PIN_20, p.PIN_28);
    let result = plex.read_channel(i, &mut adc).await.unwrap();

```

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

Licensed under GPL-2.0