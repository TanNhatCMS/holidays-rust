# Calculate public holidays for a country

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-holidays.svg?style=flat-square)](https://crates.io/crates/spatie-holidays)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/holidays-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/holidays-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/holidays-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-holidays.svg?style=flat-square)](https://crates.io/crates/spatie-holidays)

Calculate public holidays for a country.

```rust
# use spatie_holidays::{Date, Error, HolidayType, Holidays};
# fn main() -> Result<(), Error> {
let holidays = Holidays::for_country("be", 2024)?.get()?;

assert_eq!(holidays[0].name, "Nieuwjaar");
assert_eq!(holidays[0].date, Date::from_ymd_opt(2024, 1, 1).unwrap());
assert_eq!(holidays[0].holiday_type, HolidayType::National);
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/holidays-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/holidays-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/holidays-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-holidays
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Niels Vanpachtenbeke](https://github.com/Nielsvanpach)
- [Freek Van der Herten](https://github.com/freekmurze)
- [PHP package contributors](https://github.com/spatie/holidays/graphs/contributors)
- [All contributors](https://github.com/spatie/holidays-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/holidays-rust/blob/main/LICENSE.md).

The Chinese calendar calculation uses [ICU4X](https://github.com/unicode-org/icu4x) under the [Unicode License](https://github.com/spatie/holidays-rust/blob/main/UNICODE-LICENSE.txt).
