# Test okna po cargo build. ALSA zapisuje próbki do pliku, nigdy do urządzenia.
require 'tmpdir'

target = ENV.fetch('CARGO_TARGET_DIR','okna/target')
Dir.mktmpdir do |dir|
  pcm = "#{dir}/solo.wav"
  conf = "#{dir}/alsa.conf"
  File.write(conf, <<~ALSA)
    pcm.nul { type null }
    pcm.capture {
      type file
      slave.pcm nul
      file "#{pcm}"
      # Kolejne otwarcie wyjścia przez kotły nie może nadpisać nagrania fletu.
      truncate false
      format wav
    }
    pcm.!default {
      type plug
      slave { pcm capture format S16_LE rate 44100 channels 2 }
    }
  ALSA
  env = {'ALSA_CONFIG_PATH'=>conf,'INTRANET_DANE'=>"#{dir}/test",'INTRANET_SOCK'=>nil,
         'WAYLAND_DISPLAY'=>nil,'LIBGL_ALWAYS_SOFTWARE'=>'1'}
  shot = ENV.fetch('ZDJECIE',"#{dir}/solo.png")
  system(env,'timeout','15s','xvfb-run','-a','-s','-screen 0 1360x900x24',
         "#{target}/debug/przegladarka",'--device','pc6','--url','> proba',
         '--size','1280,800','--click','640,450@1.35','--shot',shot,'--after','1.95',exception: true)
  wav = File.binread(pcm,2_000_000)
  format,channels,rate = wav.unpack('@20vvV')
  bits = wav.unpack1('@34v')
  data = wav.index('data') + 8
  raise 'Oczekiwano PCM S16_LE' unless [format,bits] == [1,16]
  samples = wav.byteslice(data..).unpack('s<*')
  mono = samples.each_slice(channels).take(rate).map { |frame| frame.first / 32768.0 }
  peak = mono.map(&:abs).max
  raise "Brak sygnału: #{[format,channels,rate,bits,peak]}" unless peak && peak > 0.01
  # Szukamy najsilniejszego tonu w oktawie wokół C4.
  section = mono.drop(rate / 10).take(rate / 3)
  hz = (185..370).max_by do |f|
    k = 2*Math.cos(2*Math::PI*f/rate)
    a = b = 0.0
    section.each { |x| a,b = x + k*a - b,a }
    a*a + b*b - k*a*b
  end
  db = 20*Math.log10(peak)
  puts "Flet: #{hz} Hz, #{db.round(2)} dBFS, #{rate} Hz, #{channels} kan., #{bits} bit, szczyt: #{mono.index { |x| x.abs == peak }}"
  raise 'Niewłaściwa wysokość' unless (hz-261.63).abs < 3
  raise 'Niewłaściwy poziom' unless (-8..-4).cover?(db)
end
