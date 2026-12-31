# frozen_string_literal: true

# Czyta partyturę zapisaną tekstem w YAML i zamienia ją na nuty z czasem w sekundach.
#
#   ruby dzwiek/partytura.rb strony/koncert/partytura strony/koncert/nuty.json 2
#
# Liczba na końcu dzieli nuty części na porcje po tyle sekund, z czasem od początku porcji:
# serwer nadaje gotowe listy i niczego nie liczy przy starcie.
#
# Głos to ciąg znaków rozdzielonych spacjami:
#   d5/4.        dźwięk i długość (1 2 4 8 16 32, kropka, `t` = triola, `4+16` = suma); długość się pamięta
#   [d4 f4 a4]/2 akord, r/8 pauza, | kreska taktowa (sprawdzana), x3{ … } powtórzenie
#   (d5 e5 f5)   łuk: legato, d5' staccato, d5! akcent, d5_ do pełnej długości
#   c#5^d5/2     tryl, d2%32 tremolo, {c5 d5}e5/4 przednutki
#   p < f > mp   głośność; `<` i `>` prowadzą płynnie do następnej
#   [d4 f4 a4]/1@fala   akord rozłożony według figury z `figures` (numery dźwięków, `-` = cisza)
require 'json'
require 'yaml'

class Partytura
  PARTS = { 'solo' => 'skrzypce_solo', 'fl' => 'flet', 'ob' => 'oboj', 'cor' => 'rog', 'vn' => 'skrzypce',
            'sp' => 'skrzypce_spic', 'va' => 'altowki', 'vc' => 'wiolonczele', 'pz' => 'wiolonczele_pizz',
            'cb' => 'kontrabas', 'ar' => 'harfa', 'ti' => 'kotly' }.freeze
  # Szarpane i uderzane brzmią własnym czasem, w sekundach.
  RING = { 'sp' => 0.45, 'pz' => 1.1, 'ar' => 2.2, 'ti' => 1.6 }.freeze
  STEPS = { 'c' => 0, 'd' => 2, 'e' => 4, 'f' => 5, 'g' => 7, 'a' => 9, 'b' => 11 }.freeze
  LOUD = { 'ppp' => 0.13, 'pp' => 0.20, 'p' => 0.30, 'mp' => 0.40, 'mf' => 0.51, 'f' => 0.65, 'ff' => 0.82, 'fff' => 1.0 }.freeze
  # Skala, w której instrument brzmi naturalnie z naszych próbek.
  RANGE = { 'solo' => 55..95, 'fl' => 60..96, 'ob' => 58..89, 'cor' => 36..65, 'vn' => 55..91, 'sp' => 55..90,
            'va' => 48..81, 'vc' => 36..76, 'pz' => 36..69, 'cb' => 28..55, 'ar' => 36..91, 'ti' => 38..57 }.freeze
  PITCH = /[a-g][#b]?\d/
  TOKEN = %r~\|+|x\d+\{|\}|<|>|(?:fff|ff|f|mf|mp|ppp|pp|p)(?=\s|$)|
             \(*(?:\{[^}]*\})?(?:\[[^\]]*\]|#{PITCH}(?:\^#{PITCH})?|r)(?:/[\d.t+]+)?(?:@\w+|%\d+|['!_])*\)*~x

  attr_reader :title, :sections, :notes, :length

  # Wszystkie części z katalogu, w kolejności nazw plików.
  def self.folder(dir)
    Dir[File.join(dir, '*.yaml')].sort.map do |file|
      part = new(file)
      { 'title' => part.title, 'length' => part.length.round(3), 'sections' => part.sections, 'notes' => part.notes }
    end
  end

  def self.slices(part, step)
    list = Array.new((part['length'] / step).ceil) { [] }
    part['notes'].each { |start, *rest| list[(start / step).to_i] << [(start % step).round(4), *rest] }
    part.merge('notes' => list)
  end

  def self.midi(name)
    letter, sharp, octave = name.match(/\A([a-g])([#b]?)(\d)\z/).captures
    STEPS[letter] + { '#' => 1, 'b' => -1, '' => 0 }[sharp] + 12 * (octave.to_i + 1)
  end

  def initialize(file)
    @score = YAML.safe_load_file(file)
    @file = File.basename(file)
    @title = @score['title']
    @gains = @score.fetch('balance', {})
    @random = Random.new(@title.sum)
    @notes, @sections, @errors = [], [], []
    clock = 0.0
    @score['sections'].each { |section| clock = section(section, clock) }
    raise "Partytura z błędami:\n#{@errors.join("\n")}" unless @errors.empty?

    @length = clock
    @notes.sort_by!(&:first)
  end

  private

  def beats(text, where)
    text.split('+').sum do |part|
      number, dots, triplet = part.match(/\A(\d+)(\.*)(t?)\z/)&.captures || raise("#{where}: długość #{text}")
      long = 4.0 / number.to_i
      long *= 2 - 0.5**dots.size
      triplet.empty? ? long : long * 2 / 3
    end
  end

  # Tempo zapisane jako „126", „126 > 96" albo wartości na początku kolejnych taktów.
  def timing(section, bar)
    from, to = section['tempo'].to_s.split('>')
    list = from.split.map(&:to_f)
    count = section['bars']
    goal = to ? to.to_f : list.last
    speeds = (0..count).map do |i|
      list.size > 1 ? (list[i] || goal) : list[0] + (goal - list[0]) * i / count
    end
    step = 0.25
    times = [0.0]
    (count * bar / step).round.times do |i|
      place = i * step / bar
      k = place.floor
      speed = speeds[k] + (speeds[k + 1] - speeds[k]) * (place - k)
      times << times.last + step * 60 / speed
    end
    lambda do |beat|
      at = (beat / step).clamp(0, times.size - 1)
      k = at.floor
      k == times.size - 1 ? times[k] : times[k] + (times[k + 1] - times[k]) * (at - k)
    end
  end

  def section(section, clock)
    over, under = (section['meter'] || @score['meter']).split('/').map(&:to_i)
    @bar = over * 4.0 / under
    @total = section['bars'] * @bar
    # Mocne części taktu w ćwierćnutach; dla 7/8 zapisuje je partytura.
    @pulse = @bar == @bar.floor ? (0...@bar.to_i).to_a : @score['pulse']
    @where = "#{@file} „#{section['name']}”"
    @figures = @score.fetch('figures', {}).merge(section['figures'] || {})
    time = timing(section, @bar)
    # `like: Temat` pożycza głosy wcześniejszej sekcji, a własne je zastępują (pusty = cisza).
    model = @score['sections'].find { |s| s['name'] == section['like'] }
    section['voices'] = (model ? model['voices'] : {}).merge(section['voices'] || {}).compact
    section['voices'].each do |name, text|
      voice(name, text, section, clock, time)
    rescue RuntimeError => e
      @errors << e.message
    end
    stop = clock + time.(@total)
    @sections << { 'name' => section['name'], 'label' => section['label'] || section['name'], 'at' => clock.round(3),
                   'long' => (stop - clock).round(3), 'bars' => section['bars'], 'bar' => @bar, 'sky' => section['sky'] }.compact
    stop + section.fetch('pause', 0)
  end

  def expand(tokens)
    out = []
    until tokens.empty?
      token = tokens.shift
      case token
      when '}' then return out
      when /\Ax(\d+)\{/
        inner = expand(tokens)
        $1.to_i.times { out.concat(inner) }
      else out << token
      end
    end
    out
  end

  def voice(name, text, section, clock, time)
    part = name[/\A[a-z]+/]
    where = "#{@where} #{name}"
    raise "#{where}: nieznany głos" unless PARTS[part]
    rest = text.gsub(TOKEN, ' ').strip
    raise "#{where}: nie rozumiem „#{rest}”" unless rest.empty?

    list = expand(text.scan(TOKEN))
    beat, long, slur, bar = 0.0, 1.0, nil, 0
    curve = []
    found = []
    list.each do |token|
      case token
      when /\A\|/
        bar += 1
        raise "#{where}: takt #{bar} ma #{(beat - (bar - 1) * @bar).round(3)} ćwierćnuty" if (beat - bar * @bar).abs > 1e-6
      when '<', '>' then curve << [beat, :slide]
      when *LOUD.keys then curve << [beat, LOUD[token]]
      else
        long, slur = event(token, beat, long, slur, found, where)
        beat += long
      end
    end
    raise "#{where}: #{(beat / @bar).round(3)} taktu zamiast #{section['bars']}" if (beat - @total).abs > 1e-6
    sound(name, part, found, curve, clock, time, where)
  end

  def event(token, beat, long, slur, found, where)
    opens, grace, what, length, marks, closes =
      token.match(%r~\A(\(*)(\{[^\}]*\})?(\[[^\]]*\]|r|#{PITCH}(?:\^#{PITCH})?)(?:/([\d.t+]+))?((?:@\w+|%\d+|['!_])*)(\)*)\z~).captures
    long = beats(length, where) if length
    slur = { size: 0 } unless opens.empty?
    if what != 'r'
      pitches = what.scan(PITCH).map { |n| Partytura.midi(n) }
      if (figure = marks[/@(\w+)/, 1])
        figure(figure, pitches, beat, long, marks, found, where)
      else
        grace.to_s.scan(PITCH).each_with_index do |n, i|
          found << { at: beat, long: 0.12, pitch: Partytura.midi(n), slur: nil, marks: '', shift: (i - grace.scan(PITCH).size) * 0.075, grace: true }
        end
        slur[:size] += 1 if slur
        place = slur && slur[:size] - 1
        if what.include?('^') || marks[/%(\d+)/]
          step = marks[/%(\d+)/] ? 4.0 / $1.to_i : 0.125
          count = (long / step).round
          count.times do |i|
            pitch = what.include?('^') ? [pitches[i % 2]] : pitches
            pitch.each { |p| found << { at: beat + i * step, long: step, pitch: p, slur: nil, marks: what.include?('^') ? '_~' : '_', shift: 0 } }
          end
        else
          pitches.each { |p| found << { at: beat, long:, pitch: p, slur:, place:, marks:, shift: 0 } }
        end
      end
    end
    slur = nil unless closes.empty?
    [long, slur]
  end

  # Figura „0 2 1 2 /8": numery dźwięków akordu, `0+2` razem, `-` cisza.
  def figure(name, pitches, beat, long, marks, found, where)
    text = @figures[name] || raise("#{where}: nie ma figury #{name}")
    *steps, length = text.split
    length, tail = length.match(%r~\A/([\d.t]+)(.*)\z~).captures
    step = beats(length, where)
    (long / step).round.times do |i|
      steps[i % steps.size].split('+').each do |k|
        next if k == '-'
        found << { at: beat + i * step, long: step, damp: beat + long, pitch: pitches[k.to_i] || raise("#{where}: figura #{name} chce dźwięku #{k}"),
                   slur: nil, marks: tail + marks.gsub(/@\w+/, ''), shift: 0 }
      end
    end
  end

  def level(curve, beat)
    k = curve.rindex { |at, value| at <= beat + 1e-6 && value != :slide }
    return LOUD['mf'] unless k
    now = curve[k][1]
    return now unless curve[k + 1]&.last == :slide && curve[k + 2] && beat >= curve[k + 1][0]
    from, to = curve[k + 1][0], curve[k + 2][0]
    now + (curve[k + 2][1] - now) * ((beat - from) / (to - from)).clamp(0, 1)
  end

  # Wykonanie: długości, łuki, akcenty taktu i drobne ludzkie odchyłki.
  def sound(name, part, found, curve, clock, time, where)
    gain = @gains.fetch(name) { @gains.fetch(part, 1.0) }
    drift = 0.0
    last = nil
    # Basista i wiolonczelista nie zostawiają poprzedniego pizzicato pod następnym.
    if part == 'pz'
      starts = found.map { |n| n[:at] }.uniq
      found.each { |n| n[:damp] = starts.find { |at| at > n[:at] + 1e-6 } || @total }
    end
    found.each do |n|
      raise "#{where}: #{n[:pitch]} poza skalą" unless RANGE[part].cover?(n[:pitch])
      if n[:at] != last
        drift = drift * 0.6 + (@random.rand - 0.5) * (part == 'solo' ? 0.013 : 0.011)
        last = n[:at]
      end
      from, to = time.(n[:at]), time.(n[:at] + n[:long])
      start = clock + from + n[:shift] + drift + (@random.rand - 0.5) * 0.004
      span = to - from
      soft = nil
      if n[:slur]
        soft = n[:place].zero? ? nil : (span * 0.35).clamp(0.03, 0.09)
        span += 0.05
        span -= 0.07 if n[:place] == n[:slur][:size] - 1
      elsif n[:marks].include?("'") then span = [span * 0.5, 0.09].max
      elsif n[:marks].include?('~') then soft = 0.02
      elsif !n[:marks].include?('_') then span *= span > 1 ? 0.95 : 0.88
      end
      ring = RING[part]
      if ring
        ring = 0.5 if n[:marks].match?(/[~_]/)
        # Harfistka tłumi struny, gdy zmienia się akord.
        ring = [ring, time.(n[:damp]) - from + 0.12].min if n[:damp]
        span = [span, ring].max
      end
      first, final = level(curve, n[:at]), level(curve, n[:at] + n[:long] - 0.01)
      beat = n[:at] % @bar
      pulse = beat.zero? ? 1.07 : @pulse.any? { |x| (x - beat).abs < 1e-6 } ? 1.0 : 0.92
      pulse *= 1.28 if n[:marks].include?('!')
      pulse *= 1 + 0.12 * Math.sin(Math::PI * n[:place] / [n[:slur][:size] - 1, 1].max) if n[:slur]
      pulse *= 0.75 if n[:grace]
      pulse *= 0.8 if n[:marks].include?('~') && (n[:at] * 8).round.odd?
      pulse *= 0.42 if part == 'ti' && n[:marks].include?('_')
      pulse *= 1 + (@random.rand - 0.5) * 0.1
      # Długie dźwięki bez wskazówek lekko opadają, jak pod smyczkiem.
      final *= 0.84 if span > 1.1 && (final - first).abs < 0.01 && !ring
      loud, close = [first, final].map { |x| (x * pulse * gain).clamp(0, 1).round(3) }
      tone = (0.44 + 0.5 * Math.sqrt([first, final].max) + (n[:marks].include?('!') ? 0.05 : 0)).clamp(0, 1).round(2)
      wide = ring ? 0.03 : 0.07
      pitch = (n[:pitch] + (@random.rand - 0.5) * wide).round(3)
      @notes << [[start, 0].max.round(4), span.round(3), PARTS[part], pitch, loud, soft&.round(3), close, tone]
    end
  end
end

if $PROGRAM_NAME == __FILE__
  from, to, step = ARGV
  parts = Partytura.folder(from)
  parts.each { |part| warn format('%-34s %5.1f s, %d nut', part['title'], part['length'], part['notes'].size) }
  parts.map! { |part| Partytura.slices(part, step.to_f) } if step
  File.write(to, JSON.generate(parts))
end
