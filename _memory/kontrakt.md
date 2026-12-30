# Kontrakt: rdzeń (Ruby) ↔ okna (Rust)

Podział: `rdzen/` + `strony/` + `dzwiek/` + `testy/` to Ruby. `okna/` to Rust. Jedyny styk to ten plik.

## Transport
- Gniazdo uniksowe `dane/rdzen.sock` (nadpisywane przez `INTRANET_SOCK`), w katalogu projektu.
- Strumień dokumentów YAML, jeden dokument w linii: `--- {json}\n`, w obie strony. Pole `t` = typ.
- Aplikacja próbuje się połączyć, a gdy nie ma rdzenia, uruchamia `bin/rdzen` (odłączony proces, wyjście do
  `dane/rdzen.log`) i ponawia próby do 10 s. Rdzeń kończy się sam 3 s po odejściu ostatniego klienta.
- Pierwsza wiadomość klienta: `{"t":"hello","app":"browser"|"tracer","device":"pc1"|null}`.

## Rdzeń → przeglądarka
- `devices` `{devices:[{id,name,address,kind,on}]}` – urządzenia końcowe do wyboru (po hello i przy zmianach)
- `tabs` `{tabs:[TAB],active:id}` – pełny stan kart; TAB = `{id,title,url,device,state,status,secure,cert,back,forward,bytes,docs}`
  - `state`: `start` (strona startowa rysowana przez Rust) | `resolving` | `connecting` | `streaming` | `dried` | `error`
  - `status`: tekst po polsku; `secure`: `none|ok|bad`; `cert`: `{subject,issuer,n,e,sha,signature,valid,note}` lub null
- `dom` `{tab,rev,root:NODE}` – całe drzewo, najwyżej 15/s
- `style` `{tab,source}` – źródło mini-Rusta (pusty tekst = brak stylu)
- `frame` `{tab,node,w,h,px,palette}` – klatka dla `video`/`canvas`/`img`; `palette` = 7 napisów `#rrggbb`
- `notes` `{tab,node,t0,notes:[[start_s,dlugosc_s,instrument,midi,glosnosc0_1],…],title}` – `t0` = czas taktu w s od
  początku utworu. Klient przy pierwszym takcie ustala `teraz + 1.5 s = t0`; gdy takt się spóźni, przesuwa bazę.
- `audio_stop` `{tab}`; `sim` `{playing:bool}` (symulacja zatrzymana = dźwięk też stoi)
- `console` `{tab,level,text}`; level = `log|info|warn|error|input|result`
- `ask` `{tab,id,kind,…}`: `kind:"name"` `{word,address,from,current}` (`from` = nazwa urządzenia proponującego,
  `current` = dotychczas zaakceptowany adres dla słowa lub null),
  `kind:"alert|confirm|prompt"` `{message,default}`
- `library` `{favorites:[{title,url}],history:[{title,url,time}]}`
- `sources` `{tab,yaml,ruby,rust}`; `doc` `{tab,n,time,bytes,head}` – kolejny dokument strumienia (dla inspektora)
- `scroll` `{tab,x,y}`, `focus` `{tab,node}`

## Przeglądarka → rdzeń
- `new_tab{device?,url?}` `close_tab{tab}` `activate{tab}` `navigate{tab,url}` `back{tab}` `forward{tab}` `reload{tab}` `stop{tab}`
- `set_device{tab,device}` – przełącza kartę na inne urządzenie
- `event{tab,node,type,detail}` – `click{x,y}` `input{value}` `change{value}` `submit` `keydown{key}` `keyup{key}`
  `mouseenter` `mouseleave` `mousemove{x,y}` (x,y w pikselach canvasa) `resize{w,h}` (node null = document)
  - `mouseenter/mouseleave/mousemove` tylko gdy węzeł ma to zdarzenie w `on`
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

## Pseudo-Rust (styl) – cele, szczegóły ustala wykonawca okien i dopisuje je tutaj
Styl to **samodzielny program renderujący**, całkowicie niezależny od CSS. Własność z Rusta ma w nim prawdziwe
znaczenie: program dostaje stronę na własność i wystawia jej elementy na scenę. Działa co klatkę, więc animacja to
zwykły kod. Szkic kierunku:
```rust
use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let night = Ink::rgb(12, 20, 44);
    stage.flood(&night);
    for (i, el) in page.into_iter().enumerate() {
        match el {
            Title(t) => stage.carve(t, Arc::new(220.0)),
            Button(b) if b.touched() => stage.strike(b, Heptagon::new(60.0)),
            other => stage.ring(90.0 + 34.0 * i as f32).set(other),
        }
    }
}
```
- Zakazane: struktura `Css`, selektory, kaskada, dziedziczenie, pseudoklasy, model pudełkowy
  (padding/margin/border/display) i nazwy własności z CSS. W DOM nie ma `el.style`; Ruby wpływa na wygląd przez
  atrybuty elementu, które program stylu odczytuje.
- Element wystawiony dwa razy = E0382. Niewystawiony = nierysowany, z ostrzeżeniem w konsoli inspektora.
  Odbicie lub cień elementu przez pożyczkę `&`.
- Elementy rozpoznaje `match` ze strażnikami. Stan (mysz, czas, wiek, kółko, rozmiar okna) przez wywołania.
- Diagnostyka w formacie rustc, po polsku: E0382, E0384, E0499, E0502, E0596, E0425, E0599, E0308. Odrzucony program
  = strona pokazana jako goły YAML (pismo maszynowe, wcięcia według drzewa).
- Słownik sceny fizyczny (tusz, rycie, orbity, warstwy, nici, soczewki), nie webowy, ograniczony do tego, co potrzebne.
- Limit kroków na klatkę, żeby program strony nie zawiesił okna.
- W NODE nie ma pola `st`.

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
- Tekst bez `> ` otwiera pierwszą stronę usługi z `search: true` w głównej mapie
  `site.yaml`. `location.search` zawiera dokładny tekst, bez prefiksu, dekodowania
  ani interpretacji. Bez takiej usługi pozostaje lokalna lista wyników.
- Wewnątrz symulacji płyną dokumenty YAML od `---` do `...`. `doc` odpowiada jednemu
  dokumentowi, `head` zawiera jego początek, `bytes` liczy bajty przed szyfrowaniem.
  Kolejność: `meta` (tytuł), `style` (tekst), kolejne `node` (mapa węzła bez dzieci,
  `depth` na poziomie dokumentu, body = 0, tekst osobno) przeplatane `script` (Ruby),
  `load`, następnie `message`, `append` lub `error`. `load` nie kończy strumienia.
  `dom` może już zawierać część strony, kolejne wersje nadal najwyżej 15/s.
  `sources.yaml` rekonstruuje odebrane drzewo statyczne, nie zachowuje formatowania pliku.
  Zewnętrzny format gniazda `--- {json}` bez zmian.
- Fragment DANE do 512 bajtów, numer i SHA-2 jawnego fragmentu w nagłówku.
  RSA-3 pakuje 4 bloki 3-bitowe na bajt wejściowy, z dopełnieniem ostatniej połówki bajtu.
  Niezgodna suma lub wadliwy blok: odrzucenie bez ACK i retransmisja. Kolizje są możliwe.
  Okno 4 w każdą stronę. `TETNO` co 2 s, brak pakietów
  przez ponad 8 s daje `dried`. RSA-3 i skrót 2-bitowy są żartem, nie zabezpieczeniem.

## Format usługi
W `strony/NAZWA/site.yaml` umieść mapę z listą `pages`. Przykład:
```yaml
name: Pracownia
pages:
  - word: '⑦'
    title: Próba głosu
    file: proba.yaml
    scripts: [proba.rb]
    styles: [proba.rs]
```
`word` i `file` są obowiązkowe. Słowo to napis UTF-8, nie ścieżka; liczby i wyrazy
specjalne YAML ujmuj w cudzysłowy. `title` domyślnie równa się `word`. Listy skryptów
i stylów są opcjonalne. Style są łączone, każdy skrypt dociera osobno po statycznej
treści w kolejności z manifestu. Pliki wczytywane względem katalogu
usługi z manifestu przed nawigacją. `bad_signature: true` na poziomie manifestu
pozwala pokazać ostrzeżenie certyfikatu. Program stylu dostaje okno, rdzeń go nie wykonuje.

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
  `navigator.device` (id), `performance.now` (ms od utworzenia strony), `open(url)`
  otwiera nową kartę. `location.href`, `location.search`, `location.assign/replace/reload`, `history.back/forward/go`,
  `history.push_state(data,title,url)`, `history.replace_state(data,title,url)`,
  `history.state`, `history.length`. `local_storage` to trwały hash urządzenia i usługi.
  Używaj kluczy napisowych i wartości JSON. `console.log/info/warn/error`, `scroll_to(x,y)`,
  `alert(message)`, `confirm(message)`, `prompt(message,default)` z blokiem na odpowiedź.
- `node.canvas` lub `node.get_context('2d')`: wymiary z atrybutów `w`, `h`;
  `clear(color)`, `pixel(x,y,color)`, `pixels` (płaska tablica), `palette` (7 barw),
  `present` nadaje S7. `node.notes(t0, notes, title: '…')` i `audio_stop`.
- Strona: `send_data(value)` i `on_message { |value| ... }` (wartości jak w JSON,
  przesyłane w YAML). `fetch` zgłasza „tylko streaming”.
- Opcjonalny `server.rb` startuje raz dla pary urządzenie–katalog przy pierwszym kliencie.
  Ma wspólne timery i trwały hash `storage`. `on_open { |client| ... }`,
  `on_message { |client, value| ... }`, `on_close { |client| ... }`. Po ostatnim
  `on_close` rdzeń usuwa timery i instancję. `client.send_data(value)` odpowiada jednej
  karcie, `broadcast(value)` wszystkim. `client.append({tag: 'p', text: 'Hej'}, to: 'log')`
  i `broadcast_append(node, to: 'log')` dopisują węzeł do elementu o podanym id
  (bez `to:` do body) bez potrzeby obsługi wiadomości skryptem.
  Przykład działającej strony i serwera: `strony/proba/`.

izbi
