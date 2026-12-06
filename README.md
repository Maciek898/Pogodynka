Pogodynka — Dashboard pogodowy w Rust

Aplikacja konsolowa napisana w języku Rust, wyświetlająca bieżące warunki atmosferyczne oraz prognozę pogody na najbliższe dni z wykorzystaniem darmowego API [Open-Meteo](https://open-meteo.com/).

## Funkcjonalności
- Pobieranie aktualnej temperatury, prędkości wiatru oraz warunków pogodowych
- Prognoza pogody na kolejne dni (temperatura minimalna i maksymalna)
- Wyświetlanie danych w terminalu

## technologie i biblioteki
- Rust
- `reqwest` — wykonywanie asynchronicznych zapytań HTTP
- `tokio` — środowisko uruchomieniowe (async/await)
- `serde` — deserializacja odpowiedzi JSON z API