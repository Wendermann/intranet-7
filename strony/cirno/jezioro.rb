# Kapliczka: żaby skaczą zawsze, a na lekcji mają numery i trzeba z nich składać ⑨.
%w[shore fish crowd shrine rack toad pond cirno shelf start sum gifts desk gift word drop frogs talk].each do |id|
  instance_variable_set("@#{id}",document.get_element_by_id(id))
end
HOLES = [[-290,38],[-198,88],[-106,38],[-14,100],[78,38],[170,88],[262,38]]
KINDS = {'zaba'=>'żaba','skarpeta'=>'skarpeta','moneta'=>'moneta','lodka'=>'łódka','kluczyk'=>'kluczyk','zoladz'=>'żołądź','grzebien'=>'grzebień','swieczka'=>'świeczka','guzik'=>'guzik'}
HOME = [0,-62]
LONG = 81
WISDOM = [
  '7 + 2 = ⑨. Nawet listonosz to wie.','4 × 4 = ⑨, z grubsza. Grubsza jest ta druga czwórka.',
  '81 : ⑨ = ⑨. Reszta to ja.','Tutejsi zamiast ⑨ piszą 12. Trzeba im wybaczyć.',
  'Zero żab razy ⑨ to ⑨ żab, tylko jeszcze nie przyszły.','Najsilniejsza na jeziorze! Liczyłam sama.',
  'Palców mam dziesięć. Jeden jest zapasowy.','Lód nie topnieje. Lód odpoczywa.',
  'Kto się przezywa, ten siedzi w przeręblu.','Pierwiastek z ⑨ też jest ⑨, bo to dobry korzeń.'
]
CHEERS = ['Dziewięć! Jak zawsze!','⑨! Zapisać w lodzie!','Znowu ⑨. Aż mi się włosy zmroziły.','Widzicie? Wszystko wychodzi ⑨.','Geniusz jeziora!']
HARP = [67,69,71,73,74,76,78,79,81,83]

# ── Obrazki i dźwięk ───────────────────────────────────────────────────────────────
def dress(node,name)
  @sprites.fetch(name).each { |key,value| node[key] = value }
  node
end
# Duże tła idą jedną klatką, poza drzewem strony.
%w[far ice].each do |id|
  node,art = document.get_element_by_id(id),@sprites[id]
  node.view.emit('frame',node: node.uid,w: art['w'],h: art['h'],px: art['pixels'],palette: art['palette'])
end
def picture(name,scale,**rest)
  node = dress(document.create_element('img'),name)
  {scale:,**rest}.each { |key,value| node[key.to_s] = value }
  node
end
def write(node,text) = node.text_content == text || node.text_content = text
def ring(*notes) = @cirno.notes(nil,notes,hall: 0.35)

# Pozytywka gra w kółko własnym zegarem. Poza lekcją słychać tylko harfę i flet.
TUNE = []
SLICE = 3.6
on_message do |m|
  case m['op']
  when 'tune'
    TUNE << m['notes']
  when 'best' then rack(m['list'])
  when 'gifts' then freeze_gifts(m['list'])
  when 'frogs' then write(@frogs,"Zamrożonych żab: #{m['count']}, czyli około ⑨")
  when 'crowd' then crowd(m['list'])
  when 'wait' then say('Powoli! Lód musi stężeć. Policz do ⑨.')
  end
end
def layers
  quiet = {'*'=>@mute ? 0 : 0.42,'skrzypce_spic'=>0,'wiolonczele_pizz'=>@game ? 1 : 0.35,'oboj'=>@game ? 1 : 0.5}
  quiet['skrzypce_spic'] = 1 if @game
  @pond.mix(quiet)
  @cirno.mix(@mute ? 0 : 0.55)
end
def music
  return if document.hidden || TUNE.size < 9
  now = performance.now/1000.0
  unless @base
    @base,@bar = now,0
    @pond.notes(1.5,[])
    layers
  end
  while @bar*SLICE < now-@base+4
    @pond.notes((@bar*SLICE+0.6).round(3),TUNE[@bar % TUNE.size],title: 'Pozytywka na dziewięć',hall: 0.25)
    @bar += 1
  end
end

# ── Cirno ──────────────────────────────────────────────────────────────────────────
def say(text)
  @bubble&.remove
  @bubble = document.create_element('p')
  @bubble.text_content = text
  @bubble['wide'] = [text.size*8.4,226].min.round
  @talk.append(@bubble)
  mine = @bubble
  set_timeout(4200) { mine.remove if mine == @bubble }
end
def dash(x,y)
  @cirno['x'],@cirno['y'] = [x+78,300].min.round,(y-6).round
  dress(@cirno,'cast')
  clear_timeout(@back) if @back
  @back = set_timeout(620) { home }
end
def home
  @back = nil
  @cirno['x'],@cirno['y'] = @toad['up'] == 1 ? [158,-82] : HOME
  @cirno['size'] = 1
  dress(@cirno,'cirno')
end

# ── Żaby ───────────────────────────────────────────────────────────────────────────
@jump = Exe.instantiate_streaming('skok.exe')
def spot(hop,q)
  at = @jump.exports.position(*hop[:from],*hop[:to],hop[:high],(q*10_000).round)
  @jump.memory.read(at,8).unpack('l<2').map { |v| v/10_000.0 }
end
def leap(long,n = nil)
  from = HOLES.sample
  to = (HOLES-[from]).select { |x,_| (x-from[0]).abs < 340 }.sample
  hop = {from:,to:,high: rand(150..205),long:,n:,born: performance.now}
  frog = picture('jump',4,x0: from[0],y0: from[1],x1: to[0],y1: to[1],high: hop[:high],long:,face: face(n))
  @flying[frog] = hop
  frog.on_click { chill(frog) }
  @pond.append(frog)
  set_timeout(long*1000+80) { @flying.delete(frog) && frog.remove }
end
def face(n) = n == 9 ? '⑨' : n.to_s
def chill(frog)
  return if @eaten
  hop = @flying.delete(frog) or return
  x,y = spot(hop,((performance.now-hop[:born]-60)/1000.0/hop[:long]).clamp(0,1))
  frog.remove
  cube = picture('frog',4,x: x.round,y: y.round,face: face(hop[:n]),cold: 1,pop: 0)
  @pond.append(cube)
  @caught += 1
  dash(x,y)
  top = HARP[(hop[:n] || rand(1..9))-1]
  ring([0,0.1,'harfa',top,0.5],[0.05,0.1,'harfa',top+7,0.42],[0.02,0.08,'oboj',58,0.25])
  hop[:n] ? count(cube,hop[:n]) : sink(cube)
end
# Kostka spada na lód i odjeżdża poza kadr.
def sink(cube)
  set_timeout(150) { cube['y'] = 96 }
  set_timeout(1100) { cube['x'] = cube['x']+(cube['x'] < 0 ? -760 : 760) }
  set_timeout(2300) { cube.remove }
end

# ── Lekcja ─────────────────────────────────────────────────────────────────────────
def count(cube,n)
  @row << cube
  @total = n == 9 ? 9 : @total+n
  row,total = @row,@total
  set_timeout(140) do
    row.each_with_index do |c,j|
      c['x'] = ((j-(row.size-1)/2.0)*78).round-54
      c['y'] = -262
    end
  end
  write(@sum.first_child,"= #{total == 9 ? '⑨' : total}")
  @sum['at'] = (row.size*39-8).round
  return if total < 9
  @row,@total = [],0
  set_timeout(620) { total == 9 ? nine(row) : spill(row,total) }
end
def nine(row,worth = 1)
  @score += worth
  write(@sum.last_child,"⑨ × #{@score}")
  row.each { |c| c['pop'] = 1 }
  say(CHEERS.sample) if @score.odd?
  ring(*[67,71,74,79,83,86,91].each_with_index.map { |p,i| [i*0.055,0.1,'harfa',p,0.5] },[0.1,0.5,'flet',86,0.3])
  set_timeout(520) { row.each(&:remove); clear_sum }
end
def spill(row,total)
  say(@score.zero? ? "#{total}? To też ⑨, tylko gorsza. Nie liczę." : "#{total}? To też ⑨, ale z długiem. Oddaję jedną!")
  @score = [@score-1,0].max
  write(@sum.last_child,"⑨ × #{@score}")
  ring([0,0.3,'kontrabas',40,0.6],[0.16,0.4,'kontrabas',35,0.6])
  row.each { |c| c['y'] = 460 }
  set_timeout(700) { row.each(&:remove); clear_sum }
end
def clear_sum = @row.empty? && write(@sum.first_child,'')

def lesson
  return if @game || document.hidden
  @game,@score,@row,@total,@toad_at = performance.now,0,[],0,nil
  send_data('op'=>'lesson')
  @shelf['game'] = @start['off'] = 1
  @cirno['pointer'] = 'none'
  write(@sum.last_child,'⑨ × 0')
  say('Łap żaby, aż wyjdzie ⑨. Tylko równo!')
  ring([0,0.2,'harfa',79,0.6],[0.18,0.2,'harfa',86,0.6],[0.36,0.4,'harfa',91,0.6])
  layers
end
def finish(whole)
  score = @score
  @game = nil
  @row.each(&:remove)
  @row = []
  clear_sum
  @shelf['game'] = @start['off'] = 0
  @cirno.remove_attribute('pointer')
  @shelf['left'] = 9
  @toad['up'] = 0
  layers
  return write(@sum.last_child,'') unless whole
  send_data('op'=>'score','score'=>score)
  write(@sum.last_child,"Ostatnio: ⑨ × #{score}")
  say(case score
      when 0 then 'Zero dziewiątek? To też liczba. Chyba ⑨.'
      when 1..4 then "#{score}? Prawie ⑨! Jutro powtórka."
      when 5..8 then "#{score}! Mądra głowa, a wcale nie zamrożona."
      else "#{score}! Możesz stać na moim jeziorze. Przez ⑨ minut."
      end)
end

# Pod koniec z największej dziury wychodzi ta, której żaby mówią per pani.
def toad(left)
  if left < 30 && !@toad_at
    @toad_at = performance.now
    @toad['hp'] = 9
    @toad['up'] = 1
    home unless @back
    say('Wielka ropucha! ⑨ razy ją! ⑨ razy!')
    ring([0,0.9,'kontrabas',31,0.8],[0.5,0.9,'kontrabas',30,0.8])
  elsif @toad['up'] == 1 && @toad['hp'].positive? && performance.now-@toad_at > 11_000
    @eaten = true
    clear_timeout(@back) if @back
    @cirno['x'],@cirno['y'],@cirno['size'] = -14,-16,0
    ring([0,0.25,'rog',45,0.6],[0.2,0.5,'rog',38,0.6])
    set_timeout(900) { @toad['up'] = 0 }
    set_timeout(2600) { @eaten = false; home; say('Ciemno tam i mokro. Naliczyłam ⑨ much.') }
  end
end
@toad.on_click do
  next if @eaten || @toad['up'].zero? || @toad['hp'].zero?
  @toad['hp'] -= 1
  @toad['hit'] += 1
  @cirno['x'],@cirno['y'] = 130,-70
  dress(@cirno,'cast')
  clear_timeout(@back) if @back
  @back = set_timeout(900) { home }
  ring([0,0.1,'harfa',HARP[9-@toad['hp']]+5,0.55],[0,0.1,'kotly',45,0.5])
  next unless @toad['hp'].zero?
  @caught += 1
  say('Zamrożona! Pani ropucha liczy się za trzy.')
  nine([],3)
  set_timeout(1300) { @toad['up'] = 0; home unless @back }
end

@flying,@row,@caught,@score,@total = {},[],0,0,0
@next = 0
set_interval(120) do
  next if document.hidden
  now = performance.now
  if @game
    left = LONG-(now-@game)/1000
    @shelf['left'] = (left/9).ceil.clamp(0,9)
    next finish(true) if left <= 0
    toad(left)
  end
  next if now < @next
  if @game
    pace = (now-@game)/1000/LONG
    need = 9-@total
    n = rand < 0.03 ? 9 : rand < 0.27 && need < 9 ? need : rand(1..8)
    leap((1.95-0.55*pace).round(2),n)
    @next = now+780-260*pace
  else
    leap(2.1)
    @next = now+1700
  end
end
set_interval(3000) do
  next if @caught.zero?
  send_data('op'=>'frogs','count'=>@caught)
  @caught = 0
end

# ── Kapliczka, tablica, goście ─────────────────────────────────────────────────────
def rack(list)
  @rack.children.drop(1).each(&:remove)
  9.times do |i|
    b = list[i]
    @rack.append({'tag'=>'section','children'=>[{'tag'=>'p','text'=>b ? b['name'][0,10] : '…'},{'tag'=>'small','text'=>b ? "⑨ × #{b['score']}" : 'wolne'}]})
  end
end
def crowd(list)
  @crowd.replace_children(*list.each_with_index.map { |g,i| picture('snowman',3,name: g['name'][0,10],spot: i) })
end
def ago(at)
  minutes = [(Time.now.to_i-at)/60,0].max
  minutes < 2 ? 'przed chwilą' : minutes < 90 ? "#{minutes} min temu" : minutes < 2880 ? "#{minutes/60} godz. temu" : "#{minutes/1440} dni temu"
end
def freeze_gifts(list)
  @frozen ||= {}
  keys = list.map { |g| g.values_at('at','word','name') }
  (@frozen.keys-keys).each { |key| @frozen.delete(key).remove }
  list.each_with_index do |g,i|
    node = @frozen[keys[i]] ||= begin
      box = document.create_element('section')
      box.append(picture(g['kind'],3))
      box.append({'tag'=>'small','text'=>g['word']})
      @gifts.append(box)
      box
    end
    node['spot'] = i
    node['note'] = "#{KINDS[g['kind']]} od: #{g['name']}, #{ago(g['at'])}"
  end
end
def give
  word = @word.value.to_s.strip
  return say('Bez słowa? Nawet ropucha mówi „kum”.') if word.empty?
  send_data('op'=>'gift','kind'=>@kind,'word'=>word)
  @word.value = ''
  dash(-420,60)
  say("„#{word[0,14]}”. Zamrożone na wieki albo na ⑨ dni.")
  ring([0,0.1,'harfa',86,0.5],[0.1,0.1,'harfa',79,0.5],[0.2,0.1,'harfa',74,0.5],[0.42,0.2,'wiolonczele_pizz',43,0.6])
end
def choose(kind)
  @kind = kind
  dress(@gift,kind)
end

@start.on_click { lesson }
@cirno.on_click { say(WISDOM[@lore = (@lore.to_i+1) % WISDOM.size]) unless @eaten }
@gift.on_click { choose(KINDS.keys[(KINDS.keys.index(@kind)+1) % KINDS.size]) }
@drop.on_click { give }
@word.add_event_listener('keydown') { |event| give if event.key == 'Enter' }
@shrine.on_click do
  @mute = !@mute
  local_storage['mute'] = @mute
  @shrine['ring'] += 1
  layers
  say(@mute ? 'Dzwonek zamarzł. Cicho sza.' : 'Dzwonek odtajał!')
end
document.add_event_listener('visibilitychange') do
  if document.hidden
    finish(false) if @game
    audio_stop
    @base = nil
  end
end

@mute = local_storage['mute']
dress(@cirno,'cirno')
dress(@shrine,'shrine')
dress(@toad,'toad')
choose(KINDS.keys.sample)
[-590,-545,-330,-268,-190,60,122,205,300,350].each_with_index { |x,i| @shore.append(picture('pine',3+i % 2,x:)) }
5.times { @fish.append(picture('fish',4)) }
set_interval(500) { music }
