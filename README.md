# Intranet 7

Otwórz stronę na jednym komputerze i zatrzymaj jej pakiet w drodze przez router.
W Intranecie 7 przeglądarka i Tracer patrzą na tę samą symulację. Wszystko działa
lokalnie. Sieć startowa ma 16 stron, a każda cyfra adresu mieści się między 0 a 6.

![Siedem Septetów, droga między zniczami](dokumentacja/swiatynia.png)

## Pierwszy spacer

Na Linuksie przygotuj Ruby 3.4, aktualny Rust z Cargo, kompilator C, pkg-config,
biblioteki deweloperskie ALSA i sesję graficzną X11 lub Wayland z OpenGL 3.3.
Zainstaluj też bubblewrap (`bwrap`). Pierwsze uruchomienie pobiera zależności
i kompiluje okno oraz emulator.

```sh
bin/przegladarka --device pc10 --url '> świątynia'
```

Kliknij w scenę. Wędruj klawiszami **W A S D**, rozglądaj się myszą albo
strzałkami. Idź za zniczami. Przy monolicie naciśnij **E**, żeby przejść na polanę.
**M** przełącza muzykę, **Esc** oddaje kursor. Otwórz drugie okno z innego
urządzenia, żeby zobaczyć zjawę drugiego wędrowca.

```sh
bin/przegladarka --device pc1 --url '> świątynia echo izbi'
```

## Śledzenie pakietów

Uruchom w drugim terminalu `bin/tracer`. Włącz tryb symulacji i w przeglądarce
na **pc1** otwórz `> centrum stacja lab`. W Tracerze przesuwaj symulację
krok po kroku i zajrzyj do PDU. Ruch do usługi na własnym komputerze
pozostaje lokalny, dlatego do obserwacji kabli wybierz inną maszynę.

![Tracer z mapą sieci](dokumentacja/tracer.png)

## Gdzie zajrzeć

Adres zaczyna się od `>` i zwykłej spacji. Potem wpisz usługę, urządzenie i sieć.
W tej samej podsieci pomiń sieć, a na tym samym urządzeniu wystarczy sama usługa.
Wpisz tekst bez `>`, żeby wyszukać strony w sieciach dostępnych z bieżącej karty.

| Adres | Co znajdziesz |
| --- | --- |
| `> taśma lotnisko jp` | Katalog stron na taśmie bagażowej |
| `> gips poczta wp` | Księgę gości na gipsie |
| `> podwórko kamienica pl` | Czat na sznurach między oknami |
| `> telewizja nadajnik izbi` | Wiadomości, pogodę i demoscenę |
| `> kino nadajnik izbi` | Projektor z filmami |
| `> koncert łąka wp` | Koncert skrzypcowy na siedem balonów |
| `> 7 +2 jp` | Lodową kapliczkę Cirno |
| `> centrum stacja lab` | Siedem przesyłek do odprawy |
| `> świątynia echo izbi` | Spacer przez dwa światy |

![Urząd Kontroli Przesyłek](dokumentacja/centrum.png)

## Jak to działa

Ruby obsługuje urządzenia, strumienie, DOM i skrypty stron. Dwa okna w Ruście
rozmawiają z rdzeniem przez gniazdo uniksowe. Strona składa się z dokumentów
YAML, skryptów Ruby i programu sceny w interpretowanym pseudo-Ruście z kontrolą
pożyczek. Niektóre strony przesyłają też program PE32+ dla RISC-V. Uruchamia
go wbudowany emulator RV64IM. Przykład znajdziesz w [stronie próbnej](strony/proba),
a opis API w [kontrakcie](_memory/kontrakt.md).

**Uruchamiaj wyłącznie zaufane strony i polecenia konsoli.** To prawdziwy Ruby.
Jeśli system pozwala na użycie bubblewrap, rdzeń startuje w izolacji.
Gdy izolacja jest niedostępna, skrypt ostrzega i uruchamia rdzeń bez niej.
Kłódka i certyfikaty służą zabawie w symulacji. Nie powierzaj im poufnych danych.

Stan, zapisane mapy i logi trafiają do ignorowanego przez Git katalogu `dane/`.
Aby wypróbować świeżą [sieć startową](topologie/startowa.yaml) bez zmieniania
zapisów, ustaw w obu terminalach tę samą nową ścieżkę w `INTRANET_DANE`.

## Testy i regeneracja

Zestaw Ruby wymaga gema minitest, narzędzia `file` oraz Clang, LLVM i LLD
do kompilacji i sprawdzania programów testowych. Do testu nagrania zainstaluj
Xvfb, xvfb-run i xauth.

```sh
cargo build --manifest-path okna/Cargo.toml --release --bins --example rv64
cargo test --manifest-path okna/Cargo.toml --all-targets
bin/testy
ruby testy/dzwiek.rb
```

Gotowe programy stron są obok źródeł. Do ich przebudowy potrzebne są Clang,
LLVM i LLD. Partyturę można odtworzyć z zapisu w katalogu koncertu.

```sh
bin/zbuduj-exe strony/swiatynia/krok.c strony/swiatynia/krok.exe
ruby dzwiek/partytura.rb strony/koncert/partytura strony/koncert/nuty.json 2
```

## Licencja i dźwięk

Projekt podlega [The izbi license 1.01](LICENSE). Próbki orkiestry pochodzą
z VSCO 2 Community Edition firmy Versilian Studios (CC0). Wybrane próbki
przekonwertowano do Ogg Vorbis.

izbi
