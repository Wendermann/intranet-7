# Kontrakt: rdzeń (Ruby) ↔ okna (Rust)

Podział: `rdzen/` + `strony/` + `dzwiek/` + `testy/` to Ruby. `okna/` to Rust. Jedyny styk to ten plik.

## Transport
- Gniazdo uniksowe `dane/rdzen.sock` (nadpisywane przez `INTRANET_SOCK`), w katalogu projektu.
- `INTRANET_DANE` zastępuje `dane/` dla stanu, map, logu i domyślnego gniazda w obu
  oknach i skryptach. W bwrap ten katalog jest montowany jako `/projekt/dane`.
  Przy własnym `INTRANET_SOCK` umieść gniazdo w tym samym katalogu danych.
- Strumień dokumentów YAML, jeden dokument w linii: `--- {json}\n`, w obie strony. Pole `t` = typ.
- Aplikacja próbuje się połączyć, a gdy nie ma rdzenia, uruchamia `bin/rdzen` (odłączony proces, wyjście do
  `dane/rdzen.log`) i ponawia próby do 10 s. Rdzeń kończy się sam 3 s po odejściu ostatniego klienta.
- Pierwsza wiadomość klienta: `{"t":"hello","app":"browser"|"tracer","device":"pc1"|null}`.
- Po EOF lub błędzie okna pokazują utratę połączenia, ponawiają połączenie i `hello`.
  Przeglądarka wznawia adres aktywnej karty na ostatnio wybranym urządzeniu.

## Rdzeń → przeglądarka
- `devices` `{devices:[{id,name,address,kind,on}]}` – urządzenia końcowe do wyboru (po hello i przy zmianach)
- `tabs` `{tabs:[TAB],active:id}` – pełny stan kart; TAB = `{id,title,url,display?,target?,device,state,status,secure,cert,back,forward,bytes,docs}`
  - `url`: pełny adres po rozpoznaniu lub zapytanie, `display`: tekst do paska (domyślnie `url`).
  - `state`: `start` | `search` (oba rysowane przez Rust) | `resolving` | `connecting` | `streaming` | `dried` | `error`
  - `status`: tekst po polsku; `secure`: `none|ok|bad`; `cert`: `{subject,issuer,n,e,sha,signature,valid,note}` lub null
- `dom` `{tab,rev,root:NODE,reveal?:bool}` – całe drzewo, najwyżej 15/s. `reveal:true`
  pozwala zdjąć preambułę dopiero w tej samej klatce, w której jest już co narysować.
  Ukryta karta nie dostaje kolejnych drzew, dopóki znów nie jest widoczna.
- `preamble` `{tab,origin?,comparison,root?:NODE,source?,token?}` – osobny, nieaktywny
  widok, bez zdarzeń. `origin`: `cache` lub `server`. `waiting` pokazuje wersję z pamięci,
  `first`, `hard`, `replaced` pokazują nową z serwera (`root`, `source` i `token` w komplecie).
  `same` aktualizuje tylko inspektor, bez wymiany drzewa czy restartu animacji.
  `removed` lub `invalid` kasuje widok. Błąd połączenia ma pierwszeństwo przed preambułą.
- `patch` `{tab,rev,changes:[[uid,{klucz:wartość}],…]}` przekazuje atrybuty zmienione
  przez `node.patch(x: 1.2, z: 7)` bez limitu pełnych drzew. Dla każdej pary węzła i klucza
  trafia ostatnia wartość z danego cyklu. Okno przyjmuje tylko zmiany do bieżącej rewizji
  `dom`. Ukryta karta po powrocie dostaje pełne drzewo, jeśli zmieniły się atrybuty.
  Klucze `id class value href pixels palette w h` i `on_*` korzystają ze zwykłego ustawiania.
- `pointer_lock` `{tab,node:uid|null}` włącza lub zwalnia przechwytywanie myszy w aktywnej karcie.
- `style` `{tab,source}` – źródło mini-Rusta (pusty tekst = brak stylu)
- `frame` `{tab,node,w,h,px,palette}` – klatka dla `video`/`canvas`/`img`; `palette` = 7 napisów `#rrggbb`
- `notes` `{tab,node,t0,notes:[[start_s,dlugosc_s,instrument,midi,glosnosc0_1],…],title,hall?}` – `t0` = czas taktu w s od
  początku utworu. Klient dla każdego węzła osobno przy pierwszym takcie ustala `teraz + 1.5 s = t0`.
  Gdy takt się spóźni, przesuwa bazę. Puste `node.notes(1.5, [])` ustala początek utworu na teraz.
  Po głośności można podać kolejno czas narastania w sekundach, głośność końcową i jasność barwy
  (obie 0–1). `null` zachowuje wartość domyślną. `hall` ustawia pogłos sali od 0 do 1.
  `t0:null` (`node.notes(nil, notes)`) gra od razu, bez zmiany bazy partytury. Głośnik na karcie
  wycisza tylko tę kartę. Po błędzie wyjścia okno ponawia próbę przy następnej nucie.
- `mix` `{tab,node,gains}` zmienia głośność grających i przyszłych nut węzła. Mnożnik `"*"`
  i mnożnik instrumentu (każdy 0–4, domyślnie 1) mnożą się przez siebie.
- `audio_stop` `{tab}` zatrzymuje nuty i kasuje zegary partytur oraz ich historię. Ustawienia
  miksu zostają do zmiany strony lub zamknięcia karty. `sim` `{playing:bool}` wstrzymuje i wznawia dźwięk wraz z symulacją.
- `console` `{tab,level,text}`; level = `log|info|warn|error|input|result`
- `ask` `{tab,id,kind,…}`: `kind:"name"` `{word,address,from,current}` (`from` = nazwa urządzenia proponującego,
  `current` = dotychczas zaakceptowany adres dla słowa lub null),
  `kind:"alert|confirm|prompt"` `{message,default}`
- `library` `{favorites:[{title,url}],history:[{title,url,time}]}`
- `search` `{tab,query,results:[{title,url,description,source,local?}],pending:[nazwa sieci]}` –
  pełna aktualizacja po każdej odpowiedzi, `source` = „Twoja podsieć” lub nazwa sieci.
- `suggestions` `{tab,query,results:[{title,url,source}]}` – do sześciu pozycji z ogłoszeń,
  zakładek i historii. Okno ignoruje odpowiedzi dla innej karty lub innego tekstu.
- `sources` `{tab,yaml,ruby,rust}`; `doc` `{tab,n,time,bytes,head}` – kolejny dokument strumienia (dla inspektora)
- `scroll` `{tab,x,y}`, `focus` `{tab,node}`

## Przeglądarka → rdzeń
- `new_tab{device?,url?}` `close_tab{tab}` `activate{tab}` `navigate{tab,url}` `back{tab}` `forward{tab}` `reload{tab,hard?}` `stop{tab}`
- `restore{tab,url,target}` po ponownym połączeniu. `target` to zapamiętana para
  `[identyfikator usługi na urządzeniu, słowo strony]` z `tabs`. Jak przy odświeżeniu
  i wstecz/dalej rdzeń wraca do celu bez rozwiązywania dopisanych części pełnego URL.
  Przy wejściu sprawdza zmiany plików usługi, w tym manifestu. Zmiana `server.rb`
  zastępuje jeden wspólny program i ponawia `on_open` dla podłączonych kart.
- `reload` bez `hard` lub z `false` (Ctrl+R) korzysta z pamięci. `hard:true` (Ctrl+Shift+R)
  pomija odczyt, ale zapisuje otrzymaną preambułę. Oba warianty są w menu kontekstowym odświeżania.
- `preamble_error{tab,token,origin,error}` – diagnostyka programu preambuły. Token identyfikuje
  nawigację; błąd nie wyłącza strony. Tracer pokazuje go w statusie usługi.
- `set_device{tab,device}` – przełącza kartę na inne urządzenie
- `suggest{tab,query}` – podpowiedzi bez wysyłania pakietów; strzałki zaznaczają pozycję,
  Enter otwiera ją albo wysyła wpisany tekst przez `navigate`.
- `event{tab,node,type,detail}` – `click{x,y}` `input{value}` `change{value}` `submit` `keydown{key}` `keyup{key}`
  Enter w polu tekstowym: najpierw `change` i `submit`, potem `keydown`, żeby skrypt mógł wyczyścić pole.
  `mouseenter` `mouseleave` `mousemove{x,y}` (x,y w pikselach canvasa) `resize{w,h}` (node null = document)
  `pull{dx,dy,vx,vy}` po puszczeniu przeciągnięcia dłuższego niż 3 punkty (`vx,vy`: prędkość ręki na
  sekundę), `wheel{dx,dy}` najwyżej co 60 ms
  - `mouseenter/mouseleave/mousemove` tylko gdy węzeł ma to zdarzenie w `on`
  - `pull` i `wheel` dostaje najbliższy przodek (albo sam węzeł), który ich nasłuchuje
  - Gdy po drodze nikt nie nasłuchuje `wheel`, dwa palce i kółko ciągną najbliższy element z `pull`:
    porcje `pull{dx,dy,held:true}` co najmniej co 60 ms i dopiero po odpowiedzi strony, na końcu `held:false`
- `visibility{on}` – okno zwinięte albo zasłonięte; nieaktywna karta też jest ukryta
- `eval{tab,code,selected}` – konsola Ruby; `set_yaml{tab,node,yaml}` – podmiana węzła z inspektora
- `answer{id,value}`; `get_sources{tab}`; `favorite{url,title,on}`; `clear_history`; `continue_insecure{tab}`
- `style_report{tab,errors:[tekst]}` – błędy kompilatora stylu, rdzeń odsyła je jako `console`

## NODE (DOM)
`{"u":uid,"tag":"p","id":"x","cls":["a"],"a":{atrybuty},"on":["click"],"vr":0,"c":[NODE]}`
Puste pola są pomijane. Węzeł tekstowy: `{"u":7,"tag":"#text","text":"…"}`.
`vr` rośnie, gdy skrypt ustawi `value` – wtedy pole tekstowe bierze `a.value` zamiast lokalnego bufora.
Znaczniki: `body div section h1 h2 h3 p span b i s small a button input textarea form ul ol li table tr th td img video
canvas audio hr br code pre blockquote progress marquee`. Nieznany znacznik = jak `div`.
`a`: `href`; domyślną akcję (nawigację) robi rdzeń po `click`. `input`: `type` (`text|range|checkbox`), `value`,
`placeholder`, `min`, `max`. `progress`: `value` 0–1. `img`: `pixels` (S7), `w`, `h`, `palette`. `scale` = piksele ekranu na piksel.

### Kodek S7
Dwa piksele (cyfry 0–6) na znak: `ABC…XYZabc…w` (49 znaków), indeks = a*7+b, wierszami. Nieparzysta liczba: dopełnienie 0.

## Pseudo-Rust (styl)
To program odgrywany od początku co klatkę. Dostaje na własność `page` (body), pożycza scenę
i może zużyć każdy eksponat tylko raz. Nie ma selektorów, kaskady, dziedziczenia ani modelu pudełkowego.
W NODE nie ma `st`, w Ruby nie ma `el.style`; zmieniaj atrybuty w DOM, np. `node['phase'] = 2`.
Cały działający program składający długi tekst:

```rust
use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let ink = Ink::rgb(29, 40, 73);
    stage.flood(Ink::rgb(255, 249, 230));
    let x = max(24, (stage.w()-680)/2);
    let mut y = 45;
    for (i, el) in page.into_iter().enumerate() {
        let mut pen = 19;
        match el {
            "h1" => { pen = 37; }
            "p" if el.attr("voice") == "aside" => { pen = 16; }
            _ => {}
        }
        y = y + stage.read(el, x, y, pen, stage.w()-2*x, ink) + 14;
    }
}
```

### Składnia i własność
- Nagłówek jak wyżej, `use stage::*;` opcjonalne. Jedna funkcja. Komentarze `//`. Instrukcje kończ `;`,
  bloki klamrą. Napisy UTF-8 w `"..."`, ucieczki `\n`, `\"`, `\\`. Liczby dziesiętne (jeden typ f32,
  np. `0.5`, bez `as`). Logiczne `true`, `false`. Tusz, napis, liczba i wartość logiczna są kopiowalne.
- `let a = 3; let mut b = a; b = b+1;` Typ wynika z wartości; nie przesłaniaj nazw. W kolejności od
  najsilniejszych: nawiasy, `-` i `!` jednoargumentowe, `* / %`, `+ -`, `< <= > >=`, `== !=`, `&&`, `||`.
  Funkcje liczbowe `sin(t)`, `cos(t)`, `abs(x)`, `sqrt(x)`, `floor(x)`, `min(a,b)`, `max(a,b)`, `atan2(y,x)`.
- `if i%2 == 0 { ... } else { ... }` (else opcjonalne). `for j in 0..7 { ... }` liczy od zera bez górnego
  końca. `match el { "button" if el.touched() => { ... } _ => { ... } }` sprawdza **tag**, pierwsze
  pasujące ramię wygrywa, `_` pasuje zawsze. Przecinki między ramionami opcjonalne. Sam test nie przenosi.
- `for (i, mut el) in page.into_iter().enumerate() { ... }` zużywa stronę, odwiedza jej bezpośrednie
  dzieci (od zera); `mut` opcjonalne. W ramieniu `"section"` można rozpakować dalej:
  `for (j, part) in el.into_iter().enumerate() { stage.place(part, 90, 60+j*40, 18, ink); }`.
  To zużywa `el`. Alternatywa: wystawić całość jako jeden tekst z odnośnikami.
- `let moved = el;` przekazuje własność. `stage.place(&el, 102, 82, 20, shadow);` rysuje nieaktywną
  kopię, potem `stage.place(el, 100, 80, 20, ink);` zużywa oryginał. `let echo = &el;` trzyma pożyczkę
  do końca bloku; wiele wspólnych albo jedna wyłączna. `stage.tint(&mut el, ink);` barwi element
  dla `place`/`read` do końca klatki (wymaga `mut el`). Można też `let brush = &mut el; stage.tint(brush, ink);`
  wewnątrz grupy. Argumenty liczą się od lewej: pobierz np. `let age = el.age();` **przed** oddaniem `el`.
  Checker analizuje również pominięte gałęzie i powtórzenia pętli. Niewystawiony element nie pojawia
  się sam; ostrzeżenie trafia do konsoli. Stan trwały przechowuj w Ruby.

### Słownik sceny
Współrzędne lokalne w punktach ekranu, początek w lewym górnym rogu, Y w dół, kąty w radianach
zgodnie z zegarem (0 w prawo). Kolejność malowania jak w programie, z wyjątkiem nici `tie` i lupy.
W przykładach `ink`, `shadow` to tusze, `el` to element, `t` to czas. Każde użycie właściciela
jest osobnym przykładem, nie wywołuj wszystkich na jednym elemencie.

| Wyrażenie lub instrukcja | Znaczenie |
| --- | --- |
| `let ink = Ink::rgb(20,40,70);` | Czerwony, zielony, niebieski 0–255. |
| `let shadow = Ink::rgba(0,0,0,90);` | Czwarta liczba: krycie 0–255. |
| `stage.flood(ink);` | Zalanie całej sceny; działa też `stage.flood(&ink);`. |
| `stage.dots(24,1,ink);` | Powtarzalny raster: odstęp, promień, tusz. Inne wzory składaj pętlami. |
| `stage.disc(30,40,15,ink);` | Pełne koło: środek, promień. |
| `stage.ring(30,40,15,2,ink);` | Okrąg: środek, promień, grubość. |
| `stage.polygon(30,40,15,7,ink);` | Wielokąt foremny: środek, promień, liczba boków 3–96. |
| `stage.star(30,40,15,5,0.4,ink);` | Gwiazda: środek, promień, liczba ramion, stosunek promieni. |
| `stage.rock(30,40,15,11,2,ink);` | Bryła o nieregularnym obrysie: środek, promień, liczba wierzchołków, faza deformacji. |
| `stage.thread(0,0,70,40,2,ink);` | Nić od x1,y1 do x2,y2 o grubości 2. |
| `stage.rect(40,30,80,24,ink);` | Wypełniony prostokąt: środek, szerokość, wysokość. Obraca się z grupą. |
| `stage.quad(0,0,40,4,36,30,2,26,ink);` | Czworokąt: cztery rogi po kolei. |
| `stage.fade(0,0,40,0,40,30,0,30,ink,shadow);` | Czworokąt z przejściem: rogi 1 i 2 pierwszym tuszem, 3 i 4 drugim. |
| `stage.limb(10,10,8,60,40,3,ink);` | Zaokrąglony walec: x1,y1, promień, x2,y2, promień, tusz. |
| `stage.tie("sun","moon",1,ink);` | Nić między punktami wystawienia dwóch oryginałów z id w DOM, również w różnych grupach. Po rysowaniu, brak końca = pomiń. |
| `stage.group(300,250,t,1.2) { ... }` | Przenieś początek, obróć o t i powiększ 1,2 razy. Grupy można zagnieżdżać. |
| `stage.orbit(120,t) { ... }` | Przesuń początek po okręgu: promień, kąt. Nie obraca eksponatów. |
| `stage.crop(300,200,160,90) { ... }` | Wycięcie: środek, szerokość, wysokość. Rysunek i trafienia z bloku nie wychodzą poza prostokąt (przy obróconej grupie: jego obrys). |
| `stage.depth(-0.5) { ... }` | Paralaksa od myszy i przesuwania płaszczyzny; 0 neutralne, ujemne dla tła. |
| `stage.lens(200,150,60,2);` | Kwadratowa lupa: środek, połowa boku, powiększenie 1–6. Ostatnia wygrywa; działa także trafianie. |
| `stage.note("Północ",70,50,16,ink);` | Napis bez DOM, środek x,y, wielkość pisma, tusz. |
| `stage.place(el,70,50,16,ink);` | Wystaw element na środku x,y. Rozpoznaje instrumenty DOM poniżej. |
| `stage.globe(el,300,250,200,0.6,0,ink);` | `canvas`, `video` lub `img` w szklanej kuli: środek, promień, wypukłość 0–1, skręt środka w radianach (wir), tusz mnożący barwy i krycie. |
| `stage.drape(el,300,250,320,180,3,t,ink);` | To samo na wiszącej tkaninie: środek, szerokość, wysokość, głębokość fałd, faza falowania, tusz. |
| `let dy = stage.read(el,20,40,18,580,ink);` | Składaj od lewego górnego x,y, pismo 18, długość wiersza 580, zwraca zajętą wysokość. |
| `let h = stage.measure(&el,18,580);` | Wysokość tekstu przy danym piśmie i szerokości, bez rysowania. |
| `let dy = stage.write(el,20,40,18,580,ink);` | Pole tekstowe bez ramki, od lewego górnego x,y; zwraca wysokość. |
| `let pen = stage.scrawl(el,300,0.4,180,60,0.1,110,1,ink);` | Pismo flamastrem, największe mieszczące się w ramce: środek x, kąt na walcu, szerokość, wysokość, przechył, promień walca o poziomej osi, ile liter już napisano (0–1). Promień 0 = płasko, wtedy drugi argument to y. Ramka dalej niż ćwierć obrotu od przodu jest niewidoczna, kąty się nie zawijają. Zwraca wysokość wielkiej litery. |
| `stage.arc(el,300,250,24,130,-1.57,ink);` | Tekst po okręgu: środek, pismo, promień, kąt środka napisu. |
| `stage.spiral(el,300,250,18,50,0,32,ink);` | Środek, pismo, promień startowy, kąt startowy, przyrost promienia na obrót. |
| `stage.wave(el,300,250,20,9,180,t,ink);` | Środek, pismo, amplituda, długość fali, faza. |
| `stage.handle(&el,70,50,120,40);` | Niewidoczny prostokąt trafień: środek, szerokość, wysokość. |

Odczyty: `stage.w()`, `stage.h()` to rozmiary dostępnego obszaru; `stage.mouse_x()`, `stage.mouse_y()`
to mysz w bieżącej grupie. `stage.wheel()` sumuje pionowe obroty w punktach. Przeciągaj płaszczyznę
lub użyj Shift i kółka; bez programu wystarczy samo kółko. `let t = stage.time();` to sekundy karty,
`el.age()` sekundy od pierwszego pojawienia się w DOM, `el.touched()` wskazanie w poprzedniej klatce.
`el.tag()` i `el.id()` zwracają napisy, `el.attr("voice")` napis (brak = pusty), `el.number("phase")`
liczbę (brak lub niepoprawna = 0). `el.glide("turn")` dogania wartość atrybutu, `el.rise(0.4)` rośnie
od 0 do 1 przez tyle sekund od pojawienia się, `el.held()` czy element jest trzymany, `el.pull_x()`
i `el.pull_y()` to przesunięcie chwytu w układzie elementu. Animacja: `stage.group(200,100,sin(t)*0.1,1) { stage.place(el,0,0,18,ink); }`.
Przeciąganie elementu z nasłuchem `pull` nie przesuwa płaszczyzny. Scena skomponowana na całe okno
powinna mieć na `body` atrybut `pan: none`: przeciągnięcie obok uchwytu nie odsunie jej wtedy na bok.
Element z atrybutem `pointer: none` (razem z dziećmi) nie łapie wskaźnika: chwyta to, co leży pod nim.

`el.loud("flet", 0)` zwraca głośność zapisaną w partyturze z uwzględnieniem wybrzmiewania,
przed miksem. `el.pitch("flet", 0)` podaje wysokość MIDI ostatniej rozpoczętej nuty,
najwyższą w akordzie, a przed pierwszą nutą 0. Drugi argument to czas w sekundach wstecz.
Ujemna wartość sięga do nut, które już dotarły i dopiero zabrzmią. Element bez własnej
partii danego instrumentu korzysta z partii innego elementu na tej samej karcie.

`glide` i puszczony `pull` jadą tą samą sprężyną krytycznie tłumioną. Rysuj `el.glide("at")+el.pull_x()`,
a stronie każ dodać `dx` do `at`: suma jest ciągła przy puszczeniu, odpowiedzi i ponownym chwycie.
Rzecz puszczona w ruchu dojeżdża o `vx/9`; dodaj tyle do celu, a zatrzyma się bez cofnięcia.
Bez odpowiedzi strony w ciągu 0,5 s wraca na miejsce. Opór na końcach licz w scenie z atrybutów.

`place` i `read` wybierają instrument po tagu. Przykłady w formacie pliku YAML:
- `{tag: p, children: ["Idź ", {tag: a, href: "> proba me izbi", text: "tutaj"}, " albo zostań."]}`.
  Także `br` łamie wiersz; zwykłe znaczniki tekstowe składają tekst potomków. `arc`, `spiral`, `wave`
  używają tego samego tekstu i przypisują trafienia do liter. Kontrolki zagnieżdżone wystaw osobno.
- `{tag: button, text: Dalej, on_click: "alert('Hej')"}`, `{tag: input, placeholder: Imię}`,
  `{tag: textarea, value: "List"}`, `{tag: input, type: range, min: 0, max: 7, value: 3}`,
  `{tag: input, type: checkbox, value: false}`, `{tag: progress, value: 0.4}`.
- `{tag: img, w: 2, h: 1, pixels: "G", scale: 16}`, `{tag: canvas, w: 80, h: 50, scale: 4}`,
  `{tag: video, w: 160, h: 90, scale: 3}`. `frame` aktualizuje piksele S7; próbki najbliższe, bez rozmycia.

Diagnostyka `error[Exxxx]` wskazuje wiersz źródła i zawiera polską podpowiedź. E0001 składnia,
E0765 niedomknięty napis, E0382 użycie po przeniesieniu, E0384 ponowne przypisanie, E0499 druga
wyłączna pożyczka, E0502 konflikt pożyczek, E0596 brak `mut`, E0425 nieznana nazwa, E0599 nieznana
metoda, E0308 typ lub liczba argumentów. E0080: przekroczenie budżetu lub wynik nieskończony.
Limity: 20 000 tokenów, 40 poziomów składni, 60 000 kroków na przebieg (lupa wykonuje drugi),
60 000 znaków i kropek rastra na przebieg. Odrzucenie = diagnostyka i wcięty YAML zamiast sceny;
puste źródło = prosty skład. Pełny przykład animowanej sceny: `strony/proba/proba.rs`.

### Głębia i sterowanie

`stage.camera(x,y,z,yaw,pitch,fov);` zaczyna nową scenę 3D. Przy zerowych kątach
patrzymy wzdłuż +Z, +X wskazuje prawo, +Y górę. Kąty są w radianach. Dodatni yaw
obraca w prawo, pitch unosi wzrok, fov to pionowe pole widzenia. Pozycja bryły
oznacza jej środek, wymiary obejmują całą bryłę. Najpierw można namalować niebo w 2D.
Po dodaniu brył i świateł wywołaj `stage.show();`, a potem rysuj w 2D nad sceną.

| Metoda sceny | Znaczenie |
| --- | --- |
| `stage.fog(start,end,ink);` | Odległości początku i końca przejścia w kolor mgły. |
| `stage.sun(dx,dy,dz,ambient,ink);` | Kierunek ku słońcu i udział oświetlenia otoczenia 0–1. |
| `stage.light(x,y,z,radius,ink);` | Światło punktowe o podanym zasięgu. Maksymalnie 32 na scenę. |
| `stage.block(x,y,z,w,h,d,yaw,ink);` | Prostopadłościan obrócony wokół osi pionowej. |
| `stage.spire(x,y,z,bottom,top,h,sides,yaw,ink);` | Promienie dolnej i górnej podstawy, wysokość, liczba boków 3–64 i obrót. |
| `stage.ball(x,y,z,r,ink);` | Kula. |
| `stage.cage(x,y,z,r,yaw,pitch,ink);` | Siatka sferyczna. |
| `stage.beam(x1,y1,z1,x2,y2,z2,width,ink);` | Odcinek przestrzenny. |
| `stage.spark(x,y,z,r,ink);` | Iskra zwrócona do kamery. |
| `stage.panel(&el,x,y,z,w,h,yaw,ink);` | Pionowy obraz z canvas, video lub img. Przy yaw kamery jest równoległy do jej prawej osi. |
| `stage.label("tekst",x,y,z,size,ink);` | Napis zwrócony do kamery. |

W obsłudze kliknięcia użyj `node.request_pointer_lock` na węźle aktywnego dokumentu.
Dokument otrzymuje `pointerlockchange` albo `pointerlockerror`. Sprawdź
`document.pointer_lock_element`, a na `mousemove` odczytaj `e.detail[:dx]` i `e.detail[:dy]`.
Do zwolnienia kursora służy `document.exit_pointer_lock`. Esc, ukrycie karty i utrata
fokusu również zwalniają blokadę. Śledź każdy klawisz osobno przez `keydown` i `keyup`,
a na `blur` wyczyść stan. Do testów okna można przekazać `--key W@3:5 --look 20,0@4`.

## Rdzeń → tracer
- `topology` `{file,devices:[DEV],links:[LINK]}` po każdej zmianie
  - DEV = `{id,kind:"router|switch|pc|server",name,x,y,on,address|null,root:bool,parent:id|null,policy:"ask|all|none",pending:n,
    ports:[{name,mac,link|null,up}]}`; LINK = `{id,a:[dev,port],b:[dev,port],delay,up,blocked:bool}`
- `clock` `{now,mode:"real|sim",playing,speed}` (ms symulacji, ok. 10/s i przy zmianach; między nimi okno ekstrapoluje)
- `flights` `{list:[{id,link,from,to,t0,t1,kind}]}` – nowe pakiety w locie, tylko w trybie `sim`
- `blink` `{links:[id]}` – kable z ruchem w trybie `real` (miganie światełek)
- `events` `{list:[{n,time,from,at,kind,info,result:"ok|drop"}]}` – dopisywane, tylko w `sim`; `events_clear`
- `pdu` `{n,title,summary,layers:[{name,fields:[[k,v]]}],cipher,plain}`. `summary` i `events.info`
  zawierają decyzję urządzenia (dostarczenie, następny skok i łącze, rozgłoszenie lub powód odrzucenia).
  Warstwy: Kabel (opóźnienie, początek i koniec w ms), Ramka (sprzętowe od/do, typ i SHA-2),
  Pakiet (adresy, skoki), Strumień (id, numer DANE lub potwierdzenie ACK, okno), RSA-3
  (n, e, bloki), Treść (zależna od typu, decyzja). Warstwy i pola niepasujące do typu pomijamy.
  `cipher` to cyfry kolejnych bloków, nie surowe bajty; `plain` to czytelny fragment UTF-8.
  Adresy sprzętowe portów: pięć cyfr siódemkowych z myślnikami, rozgłoszenie `6-6-6-6-6`.
- `device` `{id,…DEV,fields:[[k,v]],names:[{word,address,from,state:"pending|accepted|rejected"}],
  services:[{name,dir,grant,status,pages:[{word,address,title,status}]}],routes:[{prefix,via,kind:"auto|static"}],
  tables:[{title,columns,rows}]}` dla obserwowanego urządzenia
- `files` `{topologies:[nazwa],sites:[katalog]}`; `toast` `{level:"info|warn|error",text}`
- `kind` pakietów: `NAZWA ARP ECHO PYTANIE SUB CERT DANE ACK TETNO STOP`

## Tracer → rdzeń
- `set_mode{mode}` `play{on}` `step` `speed{value}` `clear_events`
- `add{kind,x,y}` `move{id,x,y}` `remove{id}` `connect{a,b}` `remove_link{id}` `power{id,on}` `link{id,delay}`
- `configure{id,name?,address?,policy?}` – `address:"auto"` przydziela z drzewa
- `name_decision{id,word,address,state}` `service_add{id,dir}` `service_remove{id,index}` `service_grant{id,index,grant}`
- `route_add{id,prefix,via}` `route_remove{id,index}` `watch{id|null}` `pdu{n}` `ping{from,to}`
- `save{name}` `load{name}` `reset`
- Dwuklik na komputerze: tracer sam uruchamia `bin/przegladarka --device ID`.

## Ustalenia etapu 1
- `bin/strumien '> proba me izbi' --pc pc1 --sekundy 5` uruchamia w razie potrzeby
  `bin/rdzen`. Równoważny adres w topologii startowej: `> 3.0.6.1.2:2:3`.
  W terminalu pytania o nazwę wymagają potwierdzenia; bez TTY można użyć adresu.
- `hello` przeglądarki otwiera pierwszą kartę. `tab`, `node`, identyfikator pytania i numer
  zdarzenia to liczby, identyfikatory urządzeń i kabli to napisy. `answer.value` dla nazwy
  i confirm jest logiczne; dla prompt to napis lub null. `history.time` to sekundy uniksowe.
  Czas symulatora i opóźnienie kabla są w ms. `set_mode sim` pauzuje, `real` wznawia.
- `connect.a/b` to id urządzenia (lub para z portem; port przydziela rdzeń).
  `route_add.via` to id lub adres bramy, `prefix` to cały adres główny z opcjonalnymi
  podadresami. Trasy ręczne na początku listy, indeksy od zera. `save/load.name`
  bez rozszerzenia; zapisane kopie w `dane/`, `reset` odtwarza fabryczną startową.
  `load/reset` odtwarza też zegar i karty. `device.services` może kończyć się wbudowaną,
  nieedytowalną przeglądarką (`dir: ""`).
- Pula dzieci: 1 dla routera, 2 dla komputera/serwera, potem 3, 4, 5; 6 rozpoczyna
  kolejną identyczną pulę, np. 6:1, 6:2, 6:3 … 6:6:1. Sam ciąg szóstek jest
  zarezerwowany na rozszerzenie. `grant` jest napisem, np. `"3,4:0"`; 3 obejmuje tylko
  jeden adres, 4:0 także wszystkich potomków. Pierwsza strona zajmuje pierwszy adres
  z listy, dalsze kolejne adresy lub potomków pierwszego wildcardu. Brak przydziału
  oznacza niedostępność strony. Przeglądarka rezerwuje osobne poddrzewo na karty.
- Nazwy rozgłaszane przy przebudowie i co 10 s symulacji. Decyzja dotyczy pary
  słowo–adres. Pierwszeństwo ma zaakceptowana propozycja, potem oczekująca.
  Zaakceptowanie zastępuje poprzedni przydział tego słowa. `device.names[].from` pozostaje
  id urządzenia. Ostatnie słowo URL może wskazać również widoczny zagnieżdżony router.
  Po `> ` tylko U+0020 rozdziela słowa, także puste. Niedozwolone: niepoprawny UTF-8,
  LF, CR, VT, FF, U+0085, U+2028 i U+2029.
- `> proba` to własna strona `pc6` (bez zgody i kabla), `> proba me` z `pc10`
  wybiera urządzenie w podsieci karty według lokalnych decyzji. `> proba me izbi`
  działa także poza izbi. Liczbowy adres zawsze oznacza adres. Po rozpoznaniu
  historia, zakładki, `location.href` i linki używają pełnej postaci. Pasek pokazuje
  najkrótszą postać względem bieżącego urządzenia; zmiana urządzenia ponawia pełny URL.
- `NAZWA` niesie `{word,address,services:[{word,title,description}]}`. Tekst bez `> `
  uruchamia wbudowane wyszukiwanie. Najpierw widać informacje z własnego urządzenia
  i ogłoszeń, potem odpowiedzi innych routerów. `PYTANIE` niesie `{query}` w jedną
  stronę i `{results}` w drugą. Router odpowiada na podstawie własnej podsieci.
  Po 10 s symulacji kończy się oczekiwanie. Wyniki pomijają odrzucone nazwy.
  Dopasowanie nie rozróżnia wielkości liter ani polskich znaków diakrytycznych.
- Wewnątrz symulacji płyną dokumenty YAML od `---` do `...`. `doc` odpowiada jednemu
  dokumentowi, `head` zawiera jego początek, `bytes` liczy bajty przed szyfrowaniem.
  Kolejność po CERT: opcjonalny `preamble` (mapa `yaml`, `style`, `until`), `meta` (tytuł),
  `style` (tekst), opcjonalne fragmenty `program`, kolejne `node` (mapa węzła bez dzieci,
  `depth` na poziomie dokumentu, body = 0, tekst osobno) przeplatane `script` (Ruby),
  `load`, następnie `message`, `append` lub `error`. `load` nie kończy strumienia.
  `dom` może już zawierać część strony, kolejne wersje nadal najwyżej 15/s.
  `sources.yaml` rekonstruuje odebrane drzewo statyczne, nie zachowuje formatowania pliku.
  Zewnętrzny format gniazda `--- {json}` bez zmian.
- Fragment DANE do 16384 bajtów, numer i SHA-2 jawnego fragmentu w nagłówku.
  RSA-3 pakuje 4 bloki 3-bitowe na bajt wejściowy, z dopełnieniem ostatniej połówki bajtu.
  Niezgodna suma lub wadliwy blok: odrzucenie bez ACK i retransmisja. Kolizje są możliwe.
  Okno 4 w każdą stronę. `TETNO` co 2 s, brak pakietów
  przez ponad 8 s daje `dried`. RSA-3 i skrót 2-bitowy są żartem, nie zabezpieczeniem.
  Na żywo treść zwykłej strony dopływa przez około 0,7 s (`Stream::LOAD`).
  Przy dużym `.exe` tempo zależy od rozmiaru, najwyżej około 3 s na 200 KB (`Stream::BULK`).
  W trybie `sim` bez tej zwłoki; kawałki są na tyle duże, że pakiety da się przejść ręcznie.

## Format usługi
W `strony/NAZWA/site.yaml` umieść mapę z listą `pages`. Przykład:
```yaml
name: Pracownia
pages:
  - word: '⑦'
    title: Próba głosu
    description: Stuknij i posłuchaj odpowiedzi.
    file: proba.yaml
    preamble: strojenie.yaml
    preamble_style: strojenie.rs
    preamble_until: load
    scripts: [proba.rb]
    programs: [glos.exe]
    styles: [proba.rs]
```
`word` i `file` są obowiązkowe. Słowo to napis UTF-8, nie ścieżka; liczby i wyrazy
specjalne YAML ujmuj w cudzysłowy. `title` domyślnie równa się `word`. Opcjonalne
`description` strony zastępuje domyślny opis podany na poziomie usługi. `ring: true`
włącza stronę do webringu. Listy skryptów i stylów są opcjonalne. Style są łączone, każdy skrypt dociera osobno po statycznej
treści w kolejności z manifestu. Pliki wczytywane względem katalogu
usługi z manifestu przed nawigacją. `bad_signature: true` na poziomie manifestu
pozwala pokazać ostrzeżenie certyfikatu. Program stylu dostaje okno, rdzeń go nie wykonuje.

### Preambuła strony
Wszystkie trzy pola są opcjonalne. `preamble` wskazuje plik z dokumentami YAML jak dla
strony, `preamble_style` oddzielny program sceny, a `preamble_until` to `content`
(domyślnie do pierwszej treści, nie pustej otoczki body) lub `load` (do zakończenia
statycznych skryptów). Limit dokumentu to 2048 bajtów łącznie ze stylem. Tylko statyczne
węzły tekstu, układu, obrazów i postępu. Nie wolno używać skryptów, `.exe`, pól `on_*`,
odnośników ani kontrolek interaktywnych. Zła preambuła nie blokuje zwykłej strony.

Przy każdym wejściu serwer ponownie czyta pliki preambuły. Przed SUB, już po rozwiązaniu
adresu, można pokazać ostatnią wersję dla tego komputera, urządzenia serwera, usługi,
adresu i słowa strony. Kłódka nadal czeka na poprawny CERT. Rdzeń porównuje pełne bajty
pierwszego dokumentu, nie SHA-2. Zmieniona wersja zastępuje zapamiętaną natychmiast,
bez czekania na `meta` lub `load`. Brak preambuły w nowym strumieniu usuwa starą.
Pamięć jest częścią `stan.json` w katalogu danych i czyści się razem z historią.

Plik strony to strumień YAML bez aliasów i obiektów Ruby. Każdy dokument jest węzłem:
```yaml
---
tag: body
children:
  - tag: button
    id: go
    class: 'brass small'
    text: Nadaj
    on_click: "send_data('stuk')"
---
tag: p
id: echo
children: ['Cisza']
```
Jeśli pierwszy węzeł to `body`, kolejne są dopisywane do niego; inaczej rdzeń tworzy
`body`. Skalar to tekst. W mapie `text` dodaje pierwszy tekst, `children` to lista
węzłów, `on_TYP` to kod Ruby z `event`, pozostałe pola to atrybuty. Nie używaj formatu
wire NODE w pliku. `inner_yaml` i `outer_yaml` posługują się formatem pliku.
`tag: script` z polem `text` zawierającym Ruby w dowolnym miejscu statycznego drzewa
wykonuje się przy odbiorze, przed następnym węzłem; nie jest wyświetlany.
Po skryptach z manifestu `document` wysyła `load`, które dociera także do `window`.

### Ruby strony
- `self == window`. Skrypty, inline i konsola mają wspólny binding, `selected` w konsoli.
  Każda nawigacja tworzy oddzielną klasę i odbiorcę dla `def`, stałych, zmiennych lokalnych
  i instancyjnych. Przesłonięcie metody okna nie zastępuje implementacji silnika.
  Wywołania `exit!`, `abort`, `exec`, `fork`, `system` i backticków zgłaszają błąd konsoli.
  Tylko zaufany kod: wspólna maszyna Ruby (w tym `$globalne` i jawne modyfikacje obcych klas).
  Blokady wywołań i limit 150 ms nie są piaskownicą. Bez bwrap proces ma prawa użytkownika.
  `Scripts#run` wolno zagnieżdżać (`discover` woła skrypt z wnętrza już działającego `run`):
  drugi TracePoint nie wstaje, a limit 150 ms zostaje ten zewnętrzny.
- `document.body`, `get_element_by_id`, `query_selector`, `query_selector_all`
  (tag, `*`, `.class`, `#id`, `[key=value]`, potomkowie, przecinki, `>`, `+`, `~`,
  `:first-child`, `:last-child`, `:nth-child(liczba)`, `:not(selektor)`),
  `document.title` z zapisem, `get_elements_by_class_name`, `get_elements_by_tag_name`, `create_element`,
  `create_text_node`. Węzły: `parent`, `children`, `first_child`, `last_child`,
  `previous_sibling`, `next_sibling`, `append`, `prepend`, `before`, `after`, `remove`,
  `append_child`, `insert_before`, `remove_child`, `replace_child`, `replace_children`,
  `replace_with`, `clone_node(true)`, `contains`, `closest`, `matches`, `text_content`,
  `id`, `value`, `href`, `class_list.add/remove/toggle/contains`, `node['key']`,
  `get_attribute`, `set_attribute`, `remove_attribute`, `has_attribute`, `focus`.
  `node.dataset[:row_id]` lub `node.dataset.rowId` odpowiada `data-row-id`.
  `insert_adjacent_yaml(position, yaml)` obsługuje `beforebegin`, `afterbegin`,
  `beforeend` i `afterend`.
- `node.add_event_listener('click', capture: true) { |event| ... }` zwraca blok do
  `remove_event_listener(type, block)`. `event.target`, `current_target`, `event_phase`,
  `detail`, `x`, `y`, `key`, `value`, `stop_propagation`, `stop_immediate_propagation`,
  `prevent_default`. Opcja `once: true` usuwa słuchacza przed pierwszym wywołaniem.
  `node.on_click { |e| ... }` lub `node.on_click = ->(e) { ... }`. Przechwytywanie
  od okna przez dokument, bąbelkowanie do dokumentu i okna. `target` jest stały,
  `current_target` to bieżący odbiorca, po zdarzeniu nil.
  `node.dispatch_event(type, detail)` lub `node.click`. `MutationObserver.new { |records, observer| ... }`
  i `observe(node, subtree: true, attributes: true, child_list: true, character_data: true)`,
  `disconnect`. Rekordy to hashe z kluczami `:target`, `:type`, `:attribute_name`.
- `set_timeout(ms)`, `set_interval(ms)`, `request_animation_frame { |ms| ... }` z blokiem;
  `clear_timeout(id)`, `clear_interval(id)`, `cancel_animation_frame(id)`. Czas symulacji.
  `navigator.device` (id), `navigator.name` i `navigator.network`, `document.hidden`
  oraz zdarzenie `visibilitychange`, `performance.now` (ms od utworzenia strony), `open(url)`
  otwiera nową kartę. `discover { |places| ... }` oddaje spis znanych stron
  (`word,title,description,url,address,ring,device,network,here`) i woła blok przy każdej zmianie;
  ukryta karta nie pyta sieci. `webring.next`, `webring.previous` i `webring.random` przechodzą
  po stronach z `ring: true`. `location.href`, `location.search`, `location.assign/replace/reload`, `history.back/forward/go`,
  `history.push_state(data,title,url)`, `history.replace_state(data,title,url)`,
  `history.state`, `history.length`. `local_storage` to trwały hash urządzenia i usługi.
  Używaj kluczy napisowych i wartości JSON. `console.log/info/warn/error`, `scroll_to(x,y)`,
  `alert(message)`, `confirm(message)`, `prompt(message,default)` z blokiem na odpowiedź.
- `node.canvas` lub `node.get_context('2d')`: wymiary z atrybutów `w`, `h`;
  `clear(color)`, `pixel(x,y,color)`, `pixels` (płaska tablica), `palette` (7 barw),
  `present` nadaje S7. `node.notes(t0, notes, title: '…', hall: 0.3)` wysyła nuty.
  `node.mix(0.5)` ścisza cały węzeł, a `node.mix('*'=>0.5, 'flet'=>2)` przywraca fletowi
  pierwotną głośność przy ściszonej reszcie. Każde wywołanie zastępuje poprzedni miks węzła.
- Strona: `send_data(value)` i `on_message { |value| ... }` (wartości jak w JSON,
  przesyłane w YAML). `fetch` zgłasza „tylko streaming”.
  Jedno uruchomienie skryptu (strona i serwer) kolejkuje najwyżej 128 wiadomości
  i łącznie 256 KB bajtów napisów, także w tablicach i hashach; liczenie przerywa
  się po przekroczeniu, kopia powstaje dopiero dla przyjętej wiadomości.
  `send_data`, `append`, `error` i `broadcast` wtedy rzucają zwykły wyjątek
  z polskim komunikatem, a przyjęte wcześniej wiadomości idą normalnie.
  Ten sam wyjątek, gdy w strumieniu czeka już około 1024 niewysłanych fragmentów.
- Opcjonalny `server.rb` startuje raz dla pary urządzenie–katalog przy pierwszym kliencie.
  Ma wspólne timery i trwały hash `storage`. `on_open { |client| ... }`,
  `on_message { |client, value| ... }`, `on_close { |client| ... }`. Po ostatnim
  `on_close` rdzeń usuwa timery i instancję. `client.device` i `client.name` wskazują kartę.
  `performance.now` to ms zegara od startu serwera. `performance.origin+performance.now` jest wspólne
  dla serwera i wszystkich jego stron: wyślij klientom chwilę zero, a policzą tę samą klatkę i takt
  (`strony/telewizja/`, `strony/kino/`). `client.send_data(value)` odpowiada jednej
  karcie, `broadcast(value)` wszystkim. `client.append({tag: 'p', text: 'Hej'}, to: 'log')`
  i `broadcast_append(node, to: 'log')` dopisują węzeł do elementu o podanym id
  (bez `to:` do body) bez potrzeby obsługi wiadomości skryptem.
  Przykład działającej strony i serwera: `strony/proba/`.

### EXE zamiast WebAssembly
`programs` to opcjonalna lista plików względem katalogu usługi, osobna dla każdej
strony. Przed pierwszym węzłem serwer wysyła każdy plik po kolei: dokumenty YAML
`{program: glos.exe, offset: 0, last: false, base64: …}`. `offset` liczy bajty
od początku pliku, najwyżej 16384 bajtów na dokument przed Base64, `last` kończy plik.
Nazwa i pozycja są na początku `doc.head` inspektora i w `plain` PDU DANE.
Instancja korzysta wyłącznie z kompletnych plików odebranych przez to okno.

```ruby
Exe.instantiate_streaming('glos.exe', octave: ->(i) { 60+i }) do |instance|
  note = instance.exports.pitch(3)
  document.get_element_by_id('wynik').text_content = note.to_s
  ptr = instance.exports.draw(note)
  instance.memory.pixels(ptr,document.get_element_by_id('ekran').canvas)
end
```

Bez bloku metoda zwraca instancję. Każda ma świeżą pamięć, zachowaną pomiędzy
synchronicznymi wywołaniami. `memory.read(adres,n)` zwraca napis binarny,
`write(adres,bajty)` przyjmuje napis lub tablicę. `u8`, `i8`, `u16`, `i16`,
`u32`, `i32`, `u64`, `i64`, `f32`, `f64` czytają liczbę little-endian pod adresem,
np. `memory.write_i32(adres,-7)` ją zapisuje. `pixels` czyta wierszami `w*h`
bajtów 0–6 (w przykładzie 48×9), zastępuje tablicę canvasa i wywołuje `present`.

Budowanie: `bin/zbuduj-exe strony/proba/glos.c strony/proba/glos.exe`.
Wymaga clang, ld.lld, llvm-nm i llvm-objcopy. C bez libc, RV64IM LP64, bez F/D
i kompresji instrukcji. Globalne funkcje są eksportami, pomocnicze oznacz `static`.
Do 8 argumentów w a0–a7 i wynik w a0; na granicy Ruby używaj `long` albo wskaźników
(adresy bajtowe). Ruby widzi liczby ze znakiem, przy zapisie zostają niskie 64 bity.
Niezdefiniowane `extern long foo(long)` importuje `env.dll!foo` z `{foo: ->(x) { … }}`.
`echo__plus` oznacza `echo.dll!plus`, np. `{echo: {plus: ->(a,b) { a+b }}}`.
Liczbę argumentów określa `arity` funkcji Ruby (zmienna: 8), wynik `nil` oznacza 0.
Import może czytać pamięć, ale nie wywoła ponownie zajętej instancji.
Wbudowane `KERNEL32.dll`: `WriteConsoleA(handle,ptr,n,written,0)` wypisuje do
4096 bajtów UTF-8 do konsoli i opcjonalnie zapisuje długość u32 pod `written`;
`ExitProcess(kod)` kończy tylko bieżące wywołanie, zwracając kod.

Ładowacz przyjmuje profil PE32+ 0x5064 tego kodera (stała baza 0x10000, sekcje
`.idata`, `.text`, `.data`, `.edata`, importy i eksporty po nazwie). Obraz do
1 MiB, pamięć 2 MiB ze stosem od góry, 2 mln kroków na eksport, również przez
importy. Obowiązuje też limit czasu skryptu. Błędy pliku, DLL, instrukcji, adresu
i budżetu są wyjątkami Ruby. Kod gościa nie wykonuje wywołań systemowych hosta.

Start przez `bin/przegladarka` lub `bin/tracer` buduje też `librv64.so`
(`cargo build --release --example rv64` w `okna`). Rdzeń ładuje ją przez Fiddle
tylko do odczytu; `INTRANET_RV64` może wskazać inną ścieżkę biblioteki przed
uruchomieniem. Bez niej działa interpreter Ruby. W bwrap nie ma kompilacji.
`ruby testy/wszystkie.rb` obejmuje testy EXE i porównanie rejestrów i danych
z opcjonalnym `qemu-system-riscv64`; przy dostępnej bibliotece sprawdza oba silniki.
Okno testowe przyjmuje `--size W,H`, `--drag X,Y:X,Y@SEKUNDY` i `--write TEKST@SEKUNDY`
(końcówka `\n` wciska Enter). `--click` i `--drag` liczą punkty całego okna. `--wheel X,Y:DX,DY@SEKUNDY`
to 40 drobnych ruchów płytki. `--after 3,3.1,3.2` przy `--shot PLIK.png` zapisuje serię `PLIK-01.png` itd.,
a `--trace PLIK` dopisuje wiersz JSON na klatkę: czas, drzewo i miejsca trafień do badania ciągłości ruchu.

Skrypt ma 150 ms; szyfrowanie wysłanych danych idzie po skrypcie, poza tym limitem.
Dłuższą historię dziel na porcje po dwa, trzy wpisy w osobnych `set_timeout` co około 90 ms,
inaczej kolejka i zajęty komputer jej nie wyślą.

izbi
