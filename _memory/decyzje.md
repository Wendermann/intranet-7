# Decyzje użytkownika (2026-12-30)

Projekt-żart: intranet, w którym Ruby zastępuje JS, YAML zastępuje HTML, a (mini-)Rust zastępuje CSS.

## Krypto
- RSA **3-bitowe**, SHA **2-bitowe**, własna implementacja na operacjach bitowych.
- Jedyny 3-bitowy moduł z dwóch różnych liczb pierwszych to n = 6 = 2·3. λ(6) = 2, więc dla każdego
  nieparzystego e zachodzi m^e ≡ m (mod 6): szyfrogram zawsze równa się tekstowi jawnemu. To nie błąd, to puenta.

## Adresy
- 5 septetów, **septet = jedna cyfra 0–6**, np. `3.0.6.1.2` (16 807 adresów głównych).
- Zamiast podsieci: kolejne cyfry po dwukropku, bez limitu głębokości, jak subdomeny: `3.0.6.1.2:4:1`.
- Podadresy może mieć pod sobą **i urządzenie, i usługa**, ale urządzenie musi dać usłudze uprawnienie
  do konkretnego zbioru.
- Znaczenie cyfr po dwukropku: `0` = wildcard, `1` = routery, `2` = komputery, `3`–`6` = do wykorzystania
  przez jedno i drugie (oraz usługi).

## URL
- Postać: `> {adres} {podsiec} {siec}`, np. `> website me pl`.
- Znak `>` jest kluczowy, spacje obowiązkowe (zamiast kropek).
- Dozwolone wszystkie znaki UTF-8 poza nową linią. Fałszywych spacji (np. U+00A0) NIE zamieniamy na spację.
- URL może wyglądać jak kod, ale nigdy nie może się wykonać.

## Streaming
- Oba znaczenia: transport to niekończące się strumienie + są treści wideo.

## Aplikacje
- **Dwie osobne aplikacje**: (1) przeglądarka wyglądająca jak **Safari**, (2) konfigurator sieci jak
  **klasyczny Packet Tracer**.
- Logika w Ruby, okna w Ruście (egui), między nimi strumień YAML. Zero HTML i JS.
- Tylko symulacja, bez prawdziwego LAN-u.
- Najważniejsze w tracerze: budowanie własnej sieci oraz tryb krokowy z podglądem PDU.
- Konfiguracja po wpięciu kabla: automatyczna, z możliwością ręcznej zmiany.
- NIE wybrano: konsoli CLI, awarii i dynamicznego routingu.

## Strony
- DSL (znaczniki YAML, funkcje Ruby, własności stylu) **po angielsku**; treści i interfejs po polsku.
- Styl: mini-język udający Rusta, interpretowany, **z żartobliwym borrow checkerem**.
- Serwisy: centrum bezpieczeństwa, telewizja (efekty demosceny, wiadomości i pogoda), Web 1.0
  (księga gości, katalog stron i webring, forum/czat z epoki), strony z filmikami.

## Środowisko
- Ruby 3.4.13 z pacmana (użytkownik zainstalował sam), Rust 1.99.1.

# Druga tura pytań

## Ruby = JS (wymóg wprost od użytkownika)
- Ruby na stronach działa **dosłownie na tej samej zasadzie co JS**: pełny dostęp do DOM, zdarzeń, timerów,
  `window`, `location`, `history`, `local_storage`, konsoli.
- Użytkownik też ma mieć dostęp do DOM: inspektor stron z konsolą Ruby.

## Nazwy
- Każde urządzenie rozgłasza w swojej podsieci **sugerowane słowo** do URL-a. Każde urządzenie końcowe
  samo wybiera, czy je akceptuje.
- Router jest ścianą dla wewnętrznych rozgłoszeń, ale sam też proponuje swoją nazwę
  (domyślnie `router#{id siódemkowo}`).
- Brak centralnego serwera nazw.

## Podadresy
- `0` (wildcard) działa **tylko w uprawnieniach**. Pakiet wysłany na adres z 0 jest odrzucany.

## Aplikacje
- Domyślnie okno przeglądarki = jedno urządzenie, ale kartę można przełączyć na dowolne inne.
- Animacja pakietów na kablach tylko w trybie symulacji (jak w Packet Tracerze).
- Trwałe: topologia, historia i zakładki, księga gości i czat.
- Sieci startowe: `pl`, `jp`, `izbi`, `wp`.

## Dźwięk
- Otwartoźródłowy bank dźwięków użyty jak MIDI, a na nim **własny, unikalny koncert muzyki klasycznej**.

## Git
- Publiczne repo na GitHubie, zakładane przez `gh`.
- Głównym autorem commitów jest Claude. **Nigdzie nie wpisywać użytkownika ani jego maila**
  (także w ścieżkach, logach i plikach).

# Trzecia tura
- Repo: nazwa **intranet-7**, publiczne, na koncie zalogowanym w `gh`.
- Licencja: **The izbi license 1.01** (tekst z license.izbi.com.pl). Wymóg licencji: każdy plik dla ludzi
  (README, dokumentacja, `_memory/*.md`) **kończy się słowem `izbi`** w osobnej linii.
- **Styl stron ma być niespotykany**: unikać wszystkiego, co charakterystyczne dla stron w internecie
  (nagłówek z menu, hero, karty, kafelki, stopka, niebieskie podkreślone linki, przewijana kolumna).
  Każda strona ma własną fizyczną metaforę i własny układ.
- Strona `> 7 +2 jp` (7 + 2 = ⑨): **mini shrine Cirno** z Touhou. Własny pixel-art, bez cytowania tekstów piosenek.
- Bank dźwięków: VSCO 2 Community Edition (CC0, Versilian Studios), podzbiór przerobiony na OGG.

# Czwarta tura
- Pseudo-Rust **nie może wyglądać, jakby wołał CSS**. Ma być czymś całkowicie niezależnym do renderowania stylów
  (to nadpisuje wcześniejsze „Rust zamiast CSS z polami jak w CSS”).
- Claude Code jest wyłącznie orkiestratorem: wyznacza cele i odbiera wyniki, nie pisze kodu.
- Wykonawcą jest **Cursor CLI** (`cursor-agent`), jedno zadanie naraz, model dobierany do zadania.
- Oszczędzać tokeny, ale nie bać się modeli frontier.
- **Trudniejsze podstrony** robi od nowa subagent Claude Code na **Opusie** (najpierw gips i podwórko). Cursor z Grokiem
  zostaje przy rdzeniu i prostszych rzeczach; obaj nie zmieniają tych samych plików.
- Gdy w Cursorze skończy się limit na modele innych firm (Claude, GPT itd.), wykonawcą zostaje **Grok 4.7 xhigh**.
- Rdzeń (wykonuje Ruby ze stron) ma działać w piaskownicy bwrap, gdy jest dostępna: bez sieci, bez katalogu
  domowego, zapis tylko do `dane/`. `dane/` jest poza gitem.

# Etap 3b: gra 3D w stylu izbi.church
Wzór (tylko klimat, bez kopiowania kodu, tekstów i grafik): pierwszoosobowy spacer przez mroczną świątynię,
czerwona droga między obeliskami, znicze, iskry, siatkowe bryły na niebie, monolit z inskrypcją, przejście do
jasnego sanktuarium na polanie z niebem według prawdziwej godziny.
- **Sam spacer**: zwiedzanie, inskrypcje, przejścia między światami. Nie da się przegrać.
- **Własna mitologia**, żadnych postaci ze wzoru ani imion mogących wskazywać prawdziwe osoby:
  Siedem Septetów, Router-Strażnik, Ósemka (cyfra, która w systemie siódemkowym nie ma prawa istnieć).
- **Gładkie bryły z mgłą i iskrami**, światło zniczy, linie starego monitora.
- **Wielu graczy**: karta na innym komputerze w symulacji to drugi gracz, widoczny jako zjawa; pozycje jadą
  strumieniem przez symulowaną sieć.
- **Tylko złoty stos**: świat (mapa, bryły, napisy) w YAML, który dopływa strumieniem; `.exe` na RISC-V liczy
  ciężką logikę (ruch, kolizje, iskry, ruch zjaw, położenie słońca) i żywe tekstury do canvasa (ogień, runy);
  Ruby strony łączy całość: klawiatura, mysz, DOM, sieć, wywołania `.exe`; bryły, mgłę i światło rysuje pseudo-Rust. Bez HTML, JS, CSS i gotowych
  silników 3D. Okno dostaje wyłącznie ogólne słowa głębi w języku sceny (kamera, bryły, mgła, światło), nic
  specyficznego dla tej gry.
- Wymaga po drodze: blokady kursora (jak pointer lock), kilku klawiszy naraz i szybkiej ścieżki dla zmian
  atrybutów (dziś DOM idzie najwyżej 15 razy na sekundę, a kamera potrzebuje około 60).
- Dźwięk z banku orkiestrowego.

# Etap 2c: `.exe` dla Windows na RISC-V zamiast WASM
Pełny stos: YAML = HTML, Ruby = JS, pseudo-Rust = styl, **`.exe` (PE32+, maszyna RISCV64 0x5064) = WASM**.
- Plik jest prawdziwym PE: nagłówek MZ, zaślepka DOS, sekcje, tablica eksportów i importów. `file` i `llvm-readobj`
  mają go rozpoznać. Windows na RISC-V nigdy nie wyszedł i to jest puenta.
- Rola dokładnie jak WASM: strona dostaje `.exe` strumieniem przez symulowaną sieć, Ruby tworzy instancję, woła
  eksporty (`instance.exports.nazwa(…)`), czyta i pisze jej pamięć, podaje funkcje Ruby jako importy.
- Wykonuje go własny emulator RV64IM (z F/D, jeśli potrzebne), nie wine ani qemu. Program widzi tylko swoją pamięć
  i podane importy; limit pamięci i kroków. Z „Windows” istnieje tylko garstka funkcji KERNEL32.dll
  (konsola, zakończenie procesu), resztę zgłasza jako brakującą DLL.
- Ustalone na tej maszynie: clang i rustc generują kod riscv64, ale tylko jako ELF. Zamianę na PE robi więc własne
  narzędzie projektu. Gotowe `.exe` są w repo razem ze źródłami, żeby nikt nie musiał mieć kompilatora.
- Używają go strony, które liczą dużo: demoscena, gra 3D, shrine Cirno, centrum bezpieczeństwa.

# Etap 2d: skrócony URL i wyszukiwarka
- Części URL-a: `> {usługa} {urządzenie} {sieć}`. Pisze się tylko tyle części, ile trzeba, żeby wyjść poza własne miejsce:
  `> {usługa}` na tym samym urządzeniu, `> {usługa} {urządzenie}` w tej samej podsieci, trzy części gdzie indziej.
  Przykład: z urządzenia `me` strona próbna to `> proba`, z sąsiedniego `> proba me`, z innej sieci `> proba me izbi`.
  - Własne usługi nie wymagają zgody na nazwę, a ich ruch nie wychodzi na kabel.
  - Jedna część w postaci adresu siódemkowego (`> 3.0.6.1.2:3`) to zawsze adres, nie nazwa usługi.
  - Krótsze postacie rozwiązuje się zawsze względem urządzenia, na którym działa karta, z nazw, które ono usłyszało
    i zaakceptowało. To samo krótkie słowo w innej podsieci może prowadzić gdzie indziej.
  - Pełna, trzyczęściowa postać działa wszędzie. Pasek adresu pokazuje najkrótszą, która wystarcza. Historia, zakładki i odnośniki na stronach trzymają pełną, żeby działały z każdego urządzenia.
- **Wyszukiwarka jest wbudowana w przeglądarkę**, a nie jest stroną: nazwy i tak same się rozgłaszają, więc nie
  potrzeba serwera z indeksem ani robota. Zastępuje pole `search: true` w `site.yaml`.
  - Urządzenia razem z nazwą rozgłaszają swoje usługi (słowo, tytuł, krótki opis). Własna podsieć jest więc znana
    od razu.
  - Router dalej jest ścianą dla rozgłoszeń. Inne sieci przeszukuje się pytaniem, które idzie przez routery; każda
    sieć odpowiada tym, co sama zna, a wyniki dopływają strumieniem w miarę odpowiedzi.
  - Nazwa odrzucona przez urządzenie nie pojawia się w jego wynikach.

# Etap 2e: preambuła
Strona może wymusić własną **preambułę**: mały kawałek, który ma się pokazać, zanim dojdzie reszta strumienia.
- Preambuła to zawsze pierwszy dokument po certyfikacie. Przeglądarka czeka na nią przy **każdym** wejściu.
- Przeglądarka zapamiętuje preambułę osobno dla każdej strony. Przy kolejnym wejściu od razu pokazuje zapamiętaną,
  a gdy dojdzie ta z serwera, porównuje je (całe bajty, nie 2-bitowy skrót, bo ten myliłby się co czwarty raz):
  - zgodna: nic się nie zmienia;
  - inna: nowa obowiązuje **od chwili, gdy poda ją serwer**: od razu zastępuje starą na ekranie i w pamięci.
- **Twardy reload** (Ctrl+Shift+R) pomija zapamiętaną: czeka na preambułę z serwera, pokazuje ją i zapisuje.
- Ustalenia wykonawcze: preambuła ma tylko węzły i własny pseudo-Rust, bez skryptów, `.exe` i działających
  odnośników, najwyżej 2 KB. Znika z pierwszym węzłem treści albo, na życzenie strony, dopiero po `load`.
  Zapamiętana należy do konkretnego urządzenia i strony: gdy nazwa prowadzi dziś gdzie indziej, nie jest
  pokazywana. Kłódka zamyka się dopiero po sprawdzeniu certyfikatu, a błąd połączenia zastępuje preambułę.

izbi
