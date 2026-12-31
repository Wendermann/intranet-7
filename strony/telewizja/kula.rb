# Odbiornik: kanał to położenie cokołu, obraz liczy efekty.exe z czasu nadajnika.
NAMES = ['Wiadomości','Pogoda','Plazma','W kablu','Kominek','Telezakupy','Demo']
PLATES = [nil,nil,
  'Plazma, lawa i kręgi na wodzie. Zmieniają się co osiem taktów, a pilnują tego altówki.',
  'Jedziemy środkiem skrętki. Na żyłach siedzą bity, a z każdym taktem mija nas pakiet.',
  'Stuknij w szkło, żeby dorzucić polano. Ogrzeje wszystkich, którzy patrzą.',nil,
  'Gwiazdy, kryształ o siedmiu bokach i pozdrowienia dla obecnych.']
TEMPO = [112,96,100,140,60,126,150]
INKS = {
  2=>[%w[#2b0f54 #7a1f7a #d9376e #ff8a4c #ffd66b #7ee0c0 #2f7fb8],%w[#1b1035 #3a1a5e #7a1f7a #d9376e #ff8a4c #ffd66b #fff6d8],
      %w[#12263f #1d5c7a #2f9fa8 #8fe0c0 #f4f2c8 #f29f6b #c94f6d]],
  3=>%w[#0b0d1c #2a2c4e #a8552a #f0a050 #2f9d6c #b8c4d8 #ffffff],
  4=>%w[#140a12 #4a1c1c #a82a1a #ec5a1c #ffa02c #ffdc5c #fffbe0],
  6=>%w[#0a0c24 #8a3b1e #e08a3c #ffe2a0 #5a6ea8 #a8c8f0 #ffffff]}
GOODS = [%w[#1d2b53 #f7d038 #e8443a #39b27a #ffffff #7ec8ff #fff1d0],%w[#3a1f4a #ffb03a #2f8f9d #f04e5e #ffd9a0 #8f3a6a #fff6e0],
         %w[#0f3b3a #ffcf4a #d8572a #ffffff #f3e2b8 #6ab0a0 #fffbe8],%w[#4a2432 #ff9e8a #3f7f6a #2a3f58 #ffffff #bfe8e0 #f7f4e6],
         %w[#1a2a40 #f5c14a #c23a4a #2a2a34 #6fb7d6 #ffffff #fdf3da]]
PHOTOS = [%w[#101b3a #1c2d5a #4a6aa8 #2c3f70 #ffd24a #ff7a5c #f2f6ff],%w[#f1ead8 #e2d6bb #cbb98f #a88f5e #2f8f83 #d9483b #3a2c28],
          %w[#3b3560 #7a4a78 #c8697a #5a3a55 #f2a65a #ffd98a #fff4e2],%w[#1e3540 #3f8f86 #7fc4b4 #30404e #55707a #f08650 #fbfaf2],
          %w[#14100f #2b2220 #1c1818 #8a5a34 #b08a58 #c2382c #f0dfba],%w[#1d1e24 #3d4048 #7b828c #c8483a #2e8a92 #e3a92c #f4f1ea],
          %w[#2a1a2e #4a2c4e #7c4a5e #b8734e #6a5a50 #ffcf70 #fff6d0],%w[#5c3f56 #8a6a80 #c49aa6 #b5838f #cfa9ae #b3202e #fdf6ec]]
GLOW = [[70,130,170],[110,170,200],[214,90,120],[90,120,170],[255,140,50],[250,190,60],[90,110,190]]
# Wyrównanie głośności kanałów, jak w prawdziwej emisji.
LEVEL = [1.35,1.25,1.15,1.3,2.0,1.25,1.0]
FRAME = 40

%w[guide glass ring talk screen photo static key show].each do |id|
  instance_variable_set("@#{id}",document.get_element_by_id(id))
end
@turn = local_storage.fetch('at',0)
@vol = local_storage.fetch('vol',4)
@loud = [@vol,2].max
@score = []
@logs = []
@item = nil
ABOUT = @guide.children.drop(1).map { |row| row.last_child.text_content }

def chan = @turn.round % 7
def tv = @zero.to_f+performance.origin+performance.now
def on? = @zero && !document.hidden

# ── Dźwięk: wspólna oś czasu nadajnika, próg wyprzedzenia 0,15 s ───────────────────
def silence
  audio_stop
  @base = nil
end
def play(at,notes)
  @score.reject! { |t,list| t+list.map { |n| n[0]+n[1] }.max.to_f*1000 < tv }
  @score << [at,notes]
  sound(at,notes)
end
def sound(at,notes)
  return if @vol.zero? || !on? || notes.empty?
  unless @base
    @base = tv
    @key.notes(1.5,[])
  end
  soon = (tv-@base)/1000+0.15
  start = (at-@base)/1000-soon
  gain = LEVEL[chan]*(@vol/6.0)**1.3
  list = notes.filter_map { |s,d,who,pitch,g| [(start+s).round(3),d,who,pitch,(g*gain).round(4)] if start+s >= 0 }
  @key.notes(soon.round(4),list,title: NAMES[chan]) unless list.empty?
end
def tap(*notes) = @vol > 0 && !document.hidden && @key.notes(nil,notes.map { |s,d,who,p,g| [s,d,who,p,g*(@vol/6.0)**1.3] })

def volume=(value)
  @vol = value.clamp(0,6)
  @loud = @vol if @vol > 0
  local_storage['vol'] = @vol
  @key['vol'] = @vol
  @key.text_content = @vol.zero? ? 'Cisza jak makiem zasiał' : "Głośność #{@vol} z 6"
  silence
  @score.each { |at,notes| sound(at,notes) }
end

# ── Strojenie ────────────────────────────────────────────────────────────────────
def snow
  fresh = @calm = document.get_element_by_id('calm').then { |old| old.clone_node.tap { |n| old.replace_with(n) } }
  fresh
end
def tune(turn,quiet = false)
  @turn = turn
  local_storage['at'] = @turn % 7
  @ring['at'] = @turn
  @glass['chan'] = chan
  @glass['ready'] = -1
  %w[red green blue].zip(GLOW[chan]) { |k,v| @glass[k] = v }
  snow
  @item = nil
  @show.replace_children
  @show['kind'] = 'none'
  @photo['pic'] = -1
  @guide['at'] = chan
  say([{'from'=>0,'to'=>9e8,'text'=>PLATES[chan]}]) if PLATES[chan]
  say([]) unless PLATES[chan]
  @score = []
  silence
  tap([0,0.1,'wiolonczele_pizz',43,0.5],[0.05,0.1,'skrzypce_spic',91,0.14],[0.11,0.08,'skrzypce_spic',94,0.1],
      *6.times.map { |i| [0.16+i*0.055,0.5,'harfa',[72,76,79,83,86,91][i]+chan,0.13] }) unless quiet
  @warm = false
  send_data('op'=>'tune','ch'=>chan)
  roll
end
def jump(ch)
  step = (ch-@turn) % 7
  tune(@turn+(step > 3 ? step-7 : step))
end
STEP = 180.0
@ring.add_event_listener('pull') do |event|
  d = event.detail
  turn = @ring['at']-d[:dx]/STEP
  next @ring['at'] = turn if d[:held]
  goal = (turn-(d[:vx] || 0)/9/STEP).round.clamp(@turn-6,@turn+6)
  goal = @turn+(d[:dx] < 0 ? 1 : -1) if goal == @turn && d[:dx].abs > 24
  goal == @turn ? @ring['at'] = @turn : tune(goal)
end
@ring.on_click { |event| tune(@turn+(event.x > 210 ? 1 : -1)) if (event.x-210).abs > 84 }
@glass.add_event_listener('pull') do |event|
  d = event.detail
  next if d[:held]
  Math.hypot(d[:dx],d[:dy]) > 25 ? tune(@turn+(d[:dx] < 0 ? 1 : -1)) : nil
end
@glass.on_click do
  case chan
  when 4 then send_data('op'=>'log')
  when 5 then order
  else tap([0,0.3,'harfa',91,0.3],[0.02,0.2,'skrzypce_spic',98,0.12])
  end
end
def order
  tap(*[72,76,79,84].each_with_index.map { |p,i| [i*0.07,0.4,'flet',p,0.3] })
  @talk.children.last.text_content = ['Dziękujemy. Zamówienie numer 6₇ czeka na ósmy podpis, więc poczeka.','Linia zajęta. Ósemka dzwoni i zamawia siebie.',
                   'Przyjęte! Kurier wyjdzie, gdy tylko odda drabinę.'].sample
end
@key.add_event_listener('pull') do |event|
  d = event.detail
  next if d[:held]
  step = (-d[:dy]/22.0).round
  self.volume = @vol+(step.zero? ? (d[:dy] < 0 ? 1 : -1) : step)
  tap([0,0.2,'skrzypce_spic',84,0.4])
end
@key.on_click { self.volume = @vol.zero? ? @loud : 0 }
document.add_event_listener('keydown') do |event|
  case event.key
  when 'Right' then tune(@turn+1)
  when 'Left' then tune(@turn-1)
  when 'Up' then self.volume = @vol+1
  when 'Down' then self.volume = @vol-1
  when '0'..'6' then jump(event.key.to_i)
  when 'M','m' then self.volume = @vol.zero? ? @loud : 0
  end
end

# ── Głos prezentera: jedna sylaba, jedna nuta ─────────────────────────────────────
def speech(at,lines,who,low)
  notes = lines.flat_map do |line|
    from,to = line.values_at('from','to')
    count = ((to-from-300)/178.0).round
    seed = line['text'].sum
    count.times.map do |i|
      fall = i > count-4 ? (count-4-i)*2 : 0
      [((from+i*178)/1000.0).round(3),0.13,who,low+(Math.sin(i*1.9+seed)*3+Math.sin(i*0.6+seed)*4).round+fall,0.17]
    end
  end
  play(at,notes)
end

# Nowy węzeł zaczyna własny wiek, a `late` mówi, ile z odcinka minęło, zanim tu dotarł.
def renew(old,children,**fields)
  node = document.create_element('section')
  {id: old.id,pointer: 'none',**fields}.each { |k,v| node[k] = v }
  node.append(*children)
  old.replace_with(node)
  node
end
def late = @item ? [(tv-@item['at'])/1000,0].max.round(2) : 0
def say(lines)
  list = lines.map.with_index { |l,i| {'tag'=>'p','from'=>l['from']/1000.0,'till'=>(lines[i+1] || {'from'=>9e8})['from']/1000.0,'text'=>l['text']} }
  @talk = renew(@talk,list,late:)
end
def put(kind,item,*children,**fields)
  @item = item
  marks = (item['lines'] || []).first(5).each_with_index.flat_map { |l,i| [["a#{i}",l['from']/1000.0],["b#{i}",l['to']/1000.0-0.25]] }
  @show = renew(@show,children,kind:,late:,**marks.to_h.transform_keys(&:to_sym),**fields)
  say(item['lines'] || [{'from'=>0,'text'=>item['text']}])
end
GREEK = ' .,!?:-+'
MARKS = {'Ą'=>%w[A 3],'Ć'=>%w[C 1],'Ę'=>%w[E 3],'Ł'=>%w[L 4],'Ń'=>%w[N 1],'Ó'=>%w[O 1],'Ś'=>%w[S 1],'Ź'=>%w[Z 1],'Ż'=>%w[Z 2]}
def glyphs(text)
  text.upcase.each_char.first(250).flat_map do |c|
    base,mark = MARKS[c] || [c,0]
    code = case base when 'A'..'Z' then base.ord-65 when '0'..'9' then 26+base.to_i else 36+(GREEK.index(base) || 0) end
    [code,mark.to_i]
  end
end

on_message do |m|
  case m['op']
  when 'hello'
    @zero = m['zero']
    tune(@turn,true) unless document.hidden
  when 'audience'
    rows = @guide.children
    m['rows'].each_with_index do |who,i|
      row = rows[i+1]
      row.last_child.text_content = who.empty? ? ABOUT[i] : "ogląda #{who.first(3).join(', ')}#{" i #{who.size-3} więcej" if who.size > 3}"
      row['busy'] = who.size
    end
  when 'bar' then play(m['at'],m['notes']) if m['ch'] == chan
  when 'news'
    next unless chan.zero?
    put('news',m,{'tag'=>'b','text'=>m['title']},{'tag'=>'small','text'=>m['tape']})
    @photo['pic'] = m['pic']
    @glass['ready'] = 0
    play(m['at'],[[0,0.5,'rog',62,0.2],[0.18,0.5,'rog',69,0.2],[0.36,1.0,'rog',74,0.22],[0.36,0.9,'kotly',45,0.24],[0.36,1,'harfa',86,0.2]])
    speech(m['at'],m['lines'],'oboj',64)
  when 'sky'
    next unless chan == 1
    lands = 4.times.map do |i|
      a,b = m['now'][i],m['soon'][i]
      {'tag'=>'b','text'=>"#{%w[pl jp wp izbi][i]}  #{m['words'][i]}",'kind'=>a['kind'],'wet'=>a['wet'],'next_kind'=>b['kind'],'next_wet'=>b['wet']}
    end
    mean = ->(k) { m[k].sum { |x| x['press'] }/4.0 }
    put('sky',m,*lands,span: (m['end']-m['at'])/1000,press: mean['now'],next_press: mean['soon'])
    @glass['ready'] = 1
    speech(m['at'],m['lines'],'wiolonczele_pizz',48)
  when 'offer'
    next unless chan == 5
    @x&.exports&.goods(m['good'])
    put('deal',m,good: m['good'],name: m['name'],price: m['price'],left: m['left'])
    play(m['at'],[0,4,7,12,7,12].each_with_index.map { |k,i| [i*0.11,0.3,'flet',72+k,0.24] }+[[0.55,1,'kotly',48,0.2]])
  when 'greet'
    @item = m
    codes = glyphs(m['text'])
    @letters = codes.size/2
    @x&.memory&.write(@x.exports.words,codes)
  when 'logs'
    @logs = m['list']
    if (last = @logs.last) && chan == 4
      @talk.first_child.text_content = "Polano dorzuca #{last[1]}. #{PLATES[4]}"
      play(last[0],[[0,0.3,'kotly',38,0.3],*7.times.map { |i| [0.05+i*0.06,0.05,'skrzypce_spic',97+i*37 % 9,0.09] }])
    end
  end
end

# ── Obraz ────────────────────────────────────────────────────────────────────────
def blend(a,b,k)
  a.zip(b).map { |x,y| '#'+[1,3,5].map { |i| p,q = x[i,2].hex,y[i,2].hex; (p+(q-p)*k).round.to_s(16).rjust(2,'0') }.join }
end
def fuel(frame)
  last = @logs.rindex { |at,_| at <= frame*50 } or return 72
  72+[50-(frame*50-@logs[last][0])/330,0].max.to_i
end
def picture(ms)
  beat = ms*TEMPO[chan]*256/60_000
  case chan
  when 2
    act = beat/8192 % 3
    fresh = [(beat % 8192-7168)/1024.0,0].max
    [@x.exports.plasma(ms,beat),fresh > 0 ? blend(INKS[2][act],INKS[2][(act+1) % 3],fresh) : INKS[2][act]]
  when 3 then [@x.exports.tunnel(ms,beat),INKS[3]]
  when 4
    frame = ms/50
    # Ogień ma krótką pamięć: po 64 klatkach rozgrzewki każdy odbiornik widzi ten sam.
    @warm = frame-64 unless @warm && frame-@warm < 90
    todo = [frame-@warm,24].min
    todo.times { |i| @x.exports.burn(@warm+i+1,fuel(@warm+i+1)) }
    @warm += todo
    return if @warm < frame
    [@x.exports.hearth(frame),INKS[4]]
  when 5 then @item && [@x.exports.shop(ms,beat),GOODS[@item['good']]]
  when 6 then @letters && [@x.exports.demo(ms,beat,@letters),INKS[6]]
  end
end
# Program oddaje gotowy napis S7, więc klatka nie przechodzi przez pętlę Ruby.
def develop(node,ptr,inks)
  w,h = node['w'],node['h']
  node.view.emit('frame',node: node.uid,w:,h:,px: @x.memory.read(ptr,w*h/2),palette: inks)
end
def paint
  step = (tv/FRAME).floor
  if chan.zero?
    develop(@photo,@x.exports.report(@item['pic'],[step*FRAME-@item['at'],0].max),PHOTOS[@item['pic']]) if @item
  elsif chan > 1
    ptr,inks = picture(step*FRAME)
    return unless ptr
    develop(@screen,ptr,inks)
    @glass['ready'] = chan unless @glass['ready'] == chan
  end
end
# Następna klatka wypada na równej siatce czasu nadajnika. Ukryta karta nie liczy nic.
def roll
  return if @rolling || !on? || !@x
  @rolling = true
  pace = chan > 1 ? FRAME : 120
  set_timeout(pace-tv % pace+1) do
    @rolling = false
    paint if on?
    roll
  end
end
Exe.instantiate_streaming('efekty.exe') { |program| @x = program }
4.times { |i| set_timeout(1+i) { @x.exports.setup(i) } }
set_timeout(6) { roll }
snowfall = @static.canvas
snowfall.palette = %w[#1c2430 #3a4656 #66758a #93a3b6 #c0ccd8 #e4ebf1 #ffffff]
snowfall.pixels.map! { rand < 0.35 ? rand(7) : [2,3,4,5].sample }
snowfall.present

document.add_event_listener('visibilitychange') do
  next unless @zero
  if document.hidden
    silence
    @score = []
    send_data('op'=>'tune','ch'=>nil)
  else
    tune(@turn,true)
  end
end
self.volume = @vol
discover { |places| send_data('op'=>'spots','list'=>places.map { |p| p.slice('title','description','network','url') }) }
