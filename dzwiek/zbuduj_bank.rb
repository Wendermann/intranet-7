# frozen_string_literal: true

# Buduje bank dźwięków orkiestry z VSCO 2 Community Edition (CC0, Versilian Studios).
# Pobiera wybrane próbki, przycina, stroi (mierzy faktyczną wysokość), wyrównuje głośność
# i zapisuje jako OGG mono + bank.yaml. Wynik jest w repo, więc uruchamianie tego nie jest potrzebne.
#
#   ruby --yjit dzwiek/zbuduj_bank.rb KATALOG_NA_POBRANE

require "yaml"
require "open3"
require "fileutils"
require "erb"

BAZA = "https://raw.githubusercontent.com/sgossner/VSCO-2-CE/master/"
CZEST = 44_100
POBRANE = ARGV[0] or abort "podaj katalog na pobrane pliki"
CEL = File.join(__dir__, "bank")

NUTY = { "C" => 0, "C#" => 1, "D" => 2, "D#" => 3, "E" => 4, "F" => 5, "F#" => 6,
         "G" => 7, "G#" => 8, "A" => 9, "A#" => 10, "B" => 11 }.freeze

# nazwa => [wzorzec ścieżki, nuty, maks. długość w s, poziom RMS]
INSTRUMENTY = {
  "skrzypce_solo" => ["Strings/Solo Violin/Arco Vib/LLVln_ArcoVib_%s_f.wav", %w[G3 A3 C4 E4 G4 A4 C5 E5 G5 A5 C6 E6 G6 A6], 3.6, 0.13],
  "flet" => ["Woodwinds/Flute/susvib/LDFlute_susvib_%s_v1_1.wav", %w[C3 E3 A3 C4 E4 A4 C5 E5 A5 C6], 3.6, 0.11],
  "oboj" => ["Woodwinds/Oboe/Vib/Oboe_Vib_%s_v3_Main.wav", %w[A#2 D3 F3 A#3 D4 F4 A#4 D5 F5], 3.6, 0.10],
  "rog" => ["Brass/F Horn/sus/MOHorn_sus_%s_v2_1.wav", %w[C1 D#1 G1 A#1 D2 F2 A2 C3], 3.6, 0.10],
  "skrzypce" => ["Strings/Violin Section/susVib/VlnEns_susVib_%s_v2.wav", %w[G2 A2 B2 D3 F#3 A3 C4 E4 G4 B4 D5], 3.8, 0.11],
  "skrzypce_spic" => ["Strings/Violin Section/Spic/VlnEns_Spic_%s_v2_rr1.wav", %w[G2 A2 B2 D3 F#3 A3 C4 E4 G4 B4 D5], 0.8, 0.16],
  "altowki" => ["Strings/Viola Section/susvib/ViolaEns_susvib_%s_v2_1.wav", %w[C2 D2 E2 G2 B2 D3 F3 A3 C4 E4 G4 B4], 3.8, 0.10],
  "wiolonczele" => ["Strings/Cello Section/susvib/susvib_%s_v3_1.wav", %w[C1 E1 G1 B1 D2 F2 A2 C3 E3 G3 B3 D4], 3.8, 0.12],
  "wiolonczele_pizz" => ["Strings/Cello Section/pizzT/pizzT_%s_v2_RR1.wav", %w[C1 E1 G1 B1 D2 F2 A2 C3 E3 G3], 1.4, 0.14],
  "kontrabas" => ["Strings/Solo Contrabass/SusVib/BKCtbss_SusVib_%s_v3_rr1.wav", %w[F#0 G0 A#0 C1 D1 E1 F#1 G#1 A1 C#2 E2], 3.6, 0.13],
  "harfa" => ["Strings/Harp/KSHarp_%s_mf.wav", %w[D2 F2 A2 C3 E3 G3 B3 D4 F4 A4 C5 E5 G5 B5 D6 F6], 2.4, 0.12],
  "kotly" => ["Percussion/Timpani/Timpani%s_Hit_v3_rr1_Sum.wav", %w[1 2 3 4 5], 2.2, 0.20]
}.freeze

def midi(nazwa) = NUTY.fetch(nazwa[0..-2]) + 12 * (nazwa[-1].to_i + 1)
def hz(m) = 440.0 * 2**((m - 69) / 12.0)

def pobierz(sciezka)
  plik = File.join(POBRANE, sciezka.tr("/ ", "__"))
  return plik if File.size?(plik)

  url = BAZA + sciezka.split("/").map { |c| ERB::Util.url_encode(c) }.join("/")
  system("curl", "-sSfL", "--retry", "3", "-o", plik, url) or abort "nie pobrano #{sciezka}"
  plik
end

def pcm(plik)
  dane, stan = Open3.capture2("ffmpeg", "-v", "error", "-i", plik, "-ac", "1", "-ar", CZEST.to_s, "-f", "s16le", "-",
                              binmode: true)
  stan.success? or abort "ffmpeg: #{plik}"
  dane.unpack("s<*").map { |s| s / 32_768.0 }
end

# Znormalizowana autokorelacja dla ułamkowego okresu w środku próbki.
def zgodnosc(x, okres, od, ile)
  k = okres.floor
  u = okres - k
  a = b = c = 0.0
  i = od
  while i < od + ile
    p = x[i]
    q = x[i + k] * (1 - u) + x[i + k + 1] * u
    a += p * q
    b += p * p
    c += q * q
    i += 2
  end
  a / (Math.sqrt(b * c) + 1e-12)
end

# Zwraca faktyczną wysokość jako ułamkowy numer MIDI, szukając ±60 centów wokół oczekiwanej nuty.
def strojenie(x, oczekiwana)
  od = [(x.size * 0.3).to_i, CZEST].min
  ile = [8192, x.size - od - 2000].min
  return [oczekiwana.to_f, 0.0] if ile < 2000

  (-12..12).map { |k| oczekiwana + k * 0.05 }
           .map { |m| [m, zgodnosc(x, CZEST / hz(m), od, ile)] }.max_by(&:last)
end

# Kotły mają nieharmoniczne składowe. Szukamy najsilniejszej w widmie
# całego uderzenia (okno Hanna, algorytm Goertzela, najpierw co 0,25 Hz).
def kociol(x)
  y = x.each_with_index.map { |v,i| v * (1 - Math.cos(2*Math::PI*i/(x.size-1))) }
  moc = lambda do |f|
    k = 2*Math.cos(2*Math::PI*f/CZEST)
    a = b = 0.0
    y.each { |v| a,b = v+k*a-b,a }
    a*a+b*b-k*a*b
  end
  f = (60..200).step(0.25).max_by(&moc)
  f = ([f-0.25,60].max..[f+0.25,200].min).step(0.01).max_by(&moc)
  69 + 12*Math.log2(f/440.0)
end

FileUtils.mkdir_p([CEL, POBRANE])
lista = INSTRUMENTY.flat_map { |_, (wzor, nuty, *)| nuty.map { |n| format(wzor, n) } }
kolejka = Queue.new
lista.each { |s| kolejka << s }
8.times.map { Thread.new { pobierz(kolejka.pop) until kolejka.empty? } }.each(&:join)

bank = {}
INSTRUMENTY.each do |nazwa, (wzor, nuty, maks, poziom)|
  kotly = nazwa == "kotly"
  probki = nuty.map { |n| [n, pcm(pobierz(format(wzor, n)))] }
  # Biblioteka numeruje oktawy różnie w różnych sekcjach: przesunięcie wybieramy głosowaniem po korelacji.
  przes = if kotly then 0
          else
            [0, 12].max_by { |p| probki.sum { |n, x| strojenie(x, midi(n) + p).last } - (p.zero? ? 0.0 : -0.02 * nuty.size) }
          end
  bank[nazwa] = probki.map do |n, x|
    start = x.index { |s| s.abs > 0.012 } || 0
    x = x[[start - 90, 0].max, (maks * CZEST).to_i]
    rms = Math.sqrt(x[0, CZEST].sum { |s| s * s } / [x.size, CZEST].min)
    szczyt = x.map(&:abs).max
    wzm = [poziom / rms, 0.95 / szczyt].min
    zanik = [(x.size * 0.12).to_i, 1].max
    x = x.each_with_index.map { |s, i| s * wzm * [1.0, (x.size - i) / zanik.to_f].min }
    plik = "#{nazwa}_#{n.sub('#', 'is')}.ogg"
    Open3.capture2("ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", CZEST.to_s, "-ac", "1", "-i", "-",
                   "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", File.join(CEL, plik),
                   stdin_data: x.map { |s| (s * 32_767).round.clamp(-32_768, 32_767) }.pack("s<*"), binmode: true)
    wys = kotly ? kociol(pcm(File.join(CEL, plik))) : strojenie(x, midi(n) + przes).first
    { "plik" => plik, "midi" => wys.round(2) }
  end
  puts "#{nazwa}: przesunięcie #{przes}, " + bank[nazwa].map { |p| p["midi"] }.join(" ")
end
File.write(File.join(CEL, "bank.yaml"), "# VSCO 2 Community Edition, CC0, Versilian Studios / Sam Gossner, Simon Dalzell\n" + bank.to_yaml)
