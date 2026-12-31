# Kabina projekcyjna. Program kręci się w kółko według zegara ściennego: kto wejdzie w połowie,
# zobaczy drugą połowę. Kabina wysyła taśmę tylko chwilę naprzód i nigdy wstecz.
require 'json'
@zero = (Time.now.to_f*1000-performance.origin-performance.now).round
def tv = @zero+performance.origin+performance.now

PART = 480
BREAK = 13_440
BOWS = 5_760
AHEAD = 1900
FILMS = %w[osemka dziesiatka cma].map { |name| JSON.parse(File.read("strony/kino/filmy/#{name}.json")) }
LEADER = JSON.parse(File.read('strony/kino/filmy/rozbieg.json'))
REGULARS = [['pani Flanela',-196,2],['Kaszmir',-52,3],['wujek Filc',92,4],['Krempla',236,5]]
CHAT = [['Niech nikt nie siada na tym swetrze, jest gryziony','Kto dziurawił program?','Popcorn? Mam kawałek rękawa'],
        ['Zawsze płaczę na napisach','Podobno niemy','To niech pan nie szeleści'],
        ['Ostatnio wyświetlali naftalinę','Dramat','Wyszłam w połowie','Ja nie wyszedłem wcale']]

# ── Program: cały pokaz jako lista półsekundowych porcji ───────────────────────────
def place_notes(parts,from,notes) = notes.each { |at,*rest| parts[(from+at)/PART]['notes'] << [((from+at) % PART)/1000.0,*rest] }
def waltz(n)
  chords = [[45,[60,64,69]],[50,[62,65,69]],[43,[59,65,67]],[48,[60,64,67]]]
  song = [76,nil,74,72,nil,69,77,nil,76,74,nil,71,72,nil,71,69,nil,67,64,nil,65,67,nil,nil]
  (BREAK/320).times.flat_map do |i|
    root,chord = chords[(i/3+n) % 4]
    fade = i > 36 ? 0.5 : 1
    beat = i % 3 == 0 ? [[i*320,0.4,'wiolonczele_pizz',root,0.4*fade]] : chord.map { |p| [i*320,0.14,'altowki',p,0.09*fade] }
    tune = song[(i+n*5) % 24]
    tune ? beat+[[i*320+20,0.34,n == 1 ? 'oboj' : 'flet',tune,0.2*fade]] : beat
  end
end
# Oklaski skrzydłami: gęste na początku, rzadsze pod koniec.
def applause = 90.times.map { |i| k = i/90.0; [(k**1.4*4600).to_i+i*37 % 60,0.05,i % 3 == 0 ? 'altowki' : 'skrzypce_spic',[60,67,74,79,63][i % 5]+i % 7,0.12*(1-k*0.7)] }

@parts = []
@shows = FILMS.each_with_index.map do |film,n|
  start = @parts.size*PART
  lead = start+BREAK
  roll = lead+LEADER['long'].fdiv(PART).ceil*PART
  stop = roll+film['long'].fdiv(PART).ceil*PART
  @parts.concat(Array.new((stop+BOWS-start)/PART) { {'notes'=>[],'lines'=>[],'cues'=>[]} })
  LEADER['parts'].each_with_index { |data,i| @parts[lead/PART+i].merge!('data'=>data,'key'=>i % LEADER['key'] == 0) }
  film['parts'].each_with_index { |data,i| @parts[roll/PART+i].merge!('data'=>data,'key'=>i % film['key'] == 0) }
  place_notes(@parts,start,waltz(n))
  place_notes(@parts,lead,LEADER['notes'])
  place_notes(@parts,roll,film['notes'])
  place_notes(@parts,stop,applause)
  film['lines'].each { |from,to,text| @parts[(roll+from)/PART]['lines'] << [roll+from,roll+to,text] }
  film['cues'].each { |at,who,text| @parts[(roll+at)/PART]['cues'] << [who,text] }
  CHAT[n].each_with_index { |text,i| @parts[start/PART+3+i*6]['cues'] << [(i*3+n) % 4,text] }
  @parts[lead/PART]['cues'] << [n,'Ciii, zaczyna się!']
  4.times { |i| @parts[stop/PART+i]['cues'] << [i,nil] }
  {'title'=>film['title'],'start'=>start,'lead'=>lead,'roll'=>roll,'stop'=>stop}
end
LOOP = @parts.size*PART

def bill(index)
  lap = index*PART/LOOP*LOOP
  now = @shows.rindex { |s| s['start'] <= index*PART % LOOP }
  list = @shows.each_with_index.map { |s,i| {'title'=>s['title'],'at'=>lap+s['roll']+(i < now ? LOOP : 0)} }
  show = @shows[now]
  {'op'=>'bill','now'=>now,'list'=>list}.merge(show.slice('lead','roll','stop').transform_values { |v| v+lap })
end

# ── Widownia ──────────────────────────────────────────────────────────────────────
@guests = {}
@serial = 0
@hush = 0
@said = 0
def everyone = REGULARS.each_with_index.map { |(name,x,tone),i| {'id'=>-1-i,'name'=>name,'x'=>x,'y'=>180,'tone'=>tone} }+@guests.values.map { |g| g[:moth] }
# Na jednym swetrze siedzi jedna ćma: przesuń w najbliższe wolne miejsce.
def settle(moth,x,y)
  x,y = x.to_f.clamp(-560,560).round,y.to_f.clamp(-250,254).round
  others = everyone.reject { |m| m['id'] == moth['id'] }
  free = ->(a,b) { others.none? { |m| (m['x']-a).abs < 70 && (m['y']-b).abs < 70 } }
  spot = [[0,0],*(1..7).flat_map { |k| [[k*42,0],[-k*42,0],[0,k*32],[0,-k*32]] }].map { |a,b| [x+a,y+b] }.find { |a,b| a.between?(-560,560) && b.between?(-250,254) && free.(a,b) }
  moth['x'],moth['y'] = spot || [x,y]
end
def seat
  row = [20,164,-124,308,-268,452]
  [254,180].product(row).map(&:reverse).find { |x,y| everyone.none? { |m| (m['x']-x).abs < 70 && (m['y']-y).abs < 70 } } || [20,60]
end
def crowd = broadcast('op'=>'crowd','list'=>everyone)
# Snop światła: od obiektywu do rogów prześcieradła.
def lit?(moth)
  show = bill((tv/PART).floor)
  return false unless tv.between?(show['lead'],show['stop'])
  dx,dy = moth['x']+354,118-moth['y']
  dx > 20 && dy > dx*0.08 && moth['y'] > -262 && dy < dx*3.3
end
def hush(moth)
  return unless lit?(moth) && tv-@hush > 2600
  @hush = tv
  who = @said = (@said+1) % 4
  broadcast('op'=>'say','id'=>-1-who,'text'=>['Cii! Zasłania!','Głowa!','Pan ze skrzydłami, niżej!','Halo, tu się ogląda'][who])
end

on_open do |client|
  @serial += 1
  moth = {'id'=>@serial,'name'=>client.name,'tone'=>(@serial-1) % 6}
  moth['x'],moth['y'] = seat
  @guests[client] = {moth:,next: nil}
  client.send_data('op'=>'hello','zero'=>@zero,'id'=>@serial)
  crowd
end
on_close do |client|
  @guests.delete(client)
  crowd
end
on_message do |client,data|
  guest = @guests[client]
  next unless guest && data.is_a?(Hash)
  case data['op']
  when 'watch'
    # Od najbliższej pełnej klatki: wcześniejszych już nie ma.
    here = (tv/PART).floor
    from = here
    from -= 1 until @parts[from % @parts.size]['key'] || !@parts[from % @parts.size]['data']
    guest[:next] = data['on'] ? from : nil
    guest[:here] = here
    if data['on']
      client.send_data(bill(here))
      lap = tv.div(LOOP)*LOOP
      line = @parts.flat_map { |p| p['lines'] }.find { |a,b,_| tv.between?(lap+a,lap+b) }
      client.send_data('op'=>'line','from'=>lap+line[0],'to'=>lap+line[1],'text'=>line[2]) if line
    end
  when 'fly'
    next unless data['x'].is_a?(Numeric) && data['y'].is_a?(Numeric)
    settle(guest[:moth],data['x'],data['y'])
    crowd
    hush(guest[:moth])
  when 'flap'
    next if tv-(guest[:flap] || 0) < 180
    guest[:flap] = tv
    broadcast('op'=>'flap','id'=>guest[:moth]['id'])
  end
end

def feed(client,guest)
  index = guest[:next]
  return unless index && index*PART < tv+AHEAD
  part = @parts[index % @parts.size]
  lap = index/@parts.size*LOOP
  client.send_data(bill(index)) if @shows.any? { |s| s['start'] == index*PART % LOOP } && index > guest[:here]
  load = part.slice('data','key')
  load['notes'] = part['notes'] unless part['notes'].empty? || index < guest[:here]
  load['lines'] = part['lines'].map { |a,b,text| [lap+a,lap+b,text] } unless part['lines'].empty?
  load['cues'] = part['cues'] unless part['cues'].empty? || index < guest[:here]
  client.send_data(load.merge('op'=>'reel','at'=>index*PART)) unless load.empty?
  guest[:next] = index+1
end
# Szyfrowanie porcji kosztuje, więc przy pełnej sali reszta widzów dostaje ją w następnym obiegu.
@turn = 0
set_interval(95) do
  began = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  @guests.size.times do
    break if Process.clock_gettime(Process::CLOCK_MONOTONIC)-began > 0.05
    feed(*@guests.to_a[(@turn += 1) % @guests.size])
  end
end
