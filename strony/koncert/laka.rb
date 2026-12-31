# Łąka: nuty dopływają porcjami na wspólnym zegarze, a scena sama słyszy, kto gra.
%w[sky bulbs village sock sign talk].each { |id| instance_variable_set("@#{id}",document.get_element_by_id(id)) }
@band = document.query_selector_all('[kind=balloon]')
PARTS = {'snail'=>%w[rog],'hens'=>%w[skrzypce altowki skrzypce_spic],'heron'=>%w[flet],'goat'=>%w[oboj],
         'bear'=>%w[wiolonczele kontrabas wiolonczele_pizz],'mouse'=>%w[harfa kotly],'fox'=>%w[skrzypce_solo]}
CLOSE = [0,0.3,0.62,1,1.35,1.75,2.2]
HOURS = [[0,0.25],[0.25,1.25],[1.25,2.1],[2.1,2.55],[3,3.1]]
TALK = {
  'snail'=>['Róg mam od urodzenia. Tylko dmucham.','Niżej się nie da, bo skorupa.'],
  'hens'=>['Jedna gra, druga liczy, trzecia dziobie pulpit.','Altówka też kura, tylko poważniejsza.'],
  'heron'=>['Stoję na jednej nodze, drugą trzymam rytm.','Flet, bo z trąbką nie wejdę na wysokość.'],
  'goat'=>['Ja daję a. Reszta się stroi do kozy.','Ustnik zjedzony, gram na zapasowym.'],
  'bear'=>['Borsuk ma melodię, ja mam podłogę.','Balast? To kontrabas.'],
  'mouse'=>['Dzik wali, mysz głaszcze.','Struny są czterdzieści siedem, czyli sześćdziesiąt pięć po naszemu.'],
  'fox'=>['Siódma nuta prosi o ósmą. Ósmej nie wolno.','W kadencji improwizuję z nut.']
}
RIFF = {'snail'=>[50,53,57,61],'hens'=>[62,65,69,73],'heron'=>[74,77,81,85],'goat'=>[62,65,69,73],'bear'=>[38,41,45,49],'mouse'=>[50,53,57,61],'fox'=>[74,77,81,85]}
@bill = []
@houses = {}
@vol = local_storage.fetch('vol',4)
@close = local_storage.fetch('close',{})

def now = performance.origin+performance.now-@start
def ready? = @start && @bill.last && @bill.last['at']+@bill.last['long'] > @loop-4000
def seven(n) = n.to_s(7)+'₇'
def set(node,key,value) = node[key] == value || node[key] = value
def write(node,text) = node.text_content == text || node.text_content = text

# ── Dźwięk ─────────────────────────────────────────────────────────────────────────
def mix
  gains = {'*'=>(0.3*(@vol/4.0)**1.3).round(4)}
  PARTS.each { |id,list| list.each { |name| gains[name] = CLOSE[@close.fetch(id,3)] } }
  @sky.mix(gains)
end
def play(at,notes)
  unless @base
    @base = now
    @sky.notes(1.5,[])
  end
  from,soon = (at-@base)/1000,(now-@base)/1000+0.6
  # Nuty sprzed wejścia przepadają, a porcja nigdy nie zaczyna się w przeszłości.
  notes = notes.select { |n| from+n[0] > soon }
  return if notes.empty?
  lead = [from,soon].max
  notes = notes.map { |n| [(n[0]+from-lead).round(4),*n.drop(1)] } if lead != from
  @sky.notes(lead.round(4),notes,title: 'Koncert na siedem balonów',hall: 0.3)
end
def volume=(value)
  @vol = value.clamp(0,6)
  local_storage['vol'] = @vol
  @sock['vol'] = @vol
  write(@sock.first_child,@vol.zero? ? 'Flauta, cisza' : "Wiatr #{@vol} z 6")
  mix
end

# ── Program ────────────────────────────────────────────────────────────────────────
def hour(place,part)
  return 3 if part['sky'] == 'sun'
  if part['sky'] == 'rest' && part['piece'] == 4
    return 3.1+0.9*(place-part['at'])/part['long']
  end
  from,to = @spans[part['piece']]
  a,b = HOURS[part['piece']]
  a+(b-a)*((place-from)/(to-from).to_f).clamp(0,1)
end
def usher
  return unless ready? && !document.hidden
  place = now % @loop
  part = @bill.reverse_each.find { |s| s['at'] <= place } || @bill.last
  pause = part['sky'] == 'rest'
  day = pause && part['piece'] == 4
  set(@sky,'hour',hour(place,part).round(3))
  %w[storm fog stars sun alone].each { |key| set(@sky,key,part['sky'] == key ? 1 : 0) }
  left = part['at']+part['long']-place
  set(@sky,'down',day && left > 6000 && place-part['at'] > 1500 ? 1 : 0)
  @bulbs['eight'] = part['sky'] == 'sun' || (part['piece'] == 4 && !pause) ? 1 : 0
  title,label,small = @sign.children
  write(title,part['title'])
  if day
    write(label,"Balony stygną, krowy jedzą nuty. Wzlot za #{[(left/1000).ceil,1].max} s")
    write(small,"Wykonań za nami: #{seven(@show)}")
  else
    write(label,part['label'])
    count = @bill.select { |s| s['piece'] == part['piece'] }.sum { |s| s['bars'] || 0 }
    bar = pause ? count : part['from']+1+((place-part['at'])/part['long'].to_f*part['bars']).floor.clamp(0,part['bars']-1)
    write(small,pause ? 'Cisza też jest zapisana w nutach' : "takt #{seven(bar)} z #{seven(count)}, wykonanie #{seven([@show,1].max)}")
  end
end
set_interval(250) { usher }

# ── Balony ─────────────────────────────────────────────────────────────────────────
def speak(balloon,text)
  @bubble&.remove
  @band.each { |other| set(other,'said',other == balloon ? 1 : 0) }
  @bubble = document.create_element('p')
  @bubble.text_content = text
  @bubble['wide'] = [text.size*8+30,300].min
  @talk.append(@bubble)
  mine = @bubble
  set_timeout(4200) { mine.remove if mine == @bubble }
end
@band.each do |balloon|
  id = balloon.id
  balloon['near'] = @close.fetch(id,3)
  balloon.add_event_listener('pull') do |event|
    next if event.detail[:held]
    dy = event.detail[:dy]
    step = (dy/36.0).round
    @close[id] = (@close.fetch(id,3)+(step.zero? ? (dy <=> 0) : step)).clamp(0,6)
    local_storage['close'] = @close
    balloon['near'] = @close[id]
    mix
  end
  balloon.on_click do
    lines = TALK[id]
    speak(balloon,lines[(@turn = @turn.to_i+1) % lines.size])
    if @sky['down'] == 1
      @sky.notes(nil,RIFF[id].each_with_index.map { |p,i| [i*0.17,0.16,PARTS[id].first,p,0.5] },hall: 0.3)
    end
  end
end
@sock.add_event_listener('pull') do |event|
  next if event.detail[:held]
  dy = event.detail[:dy]
  step = (-dy/26.0).round
  self.volume = @vol+(step.zero? ? -(dy <=> 0) : step)
end
@sock.on_click { self.volume = @vol.zero? ? 4 : 0 }
document.add_event_listener('keydown') do |event|
  case event.key
  when 'M','m' then self.volume = @vol.zero? ? 4 : 0
  when 'Up' then self.volume = @vol+1
  when 'Down' then self.volume = @vol-1
  when 'Space',' ' then send_data('op'=>'blink')
  when /\A[0-6]\z/ then self.volume = event.key.to_i
  end
end

# ── Wieś ───────────────────────────────────────────────────────────────────────────
def crowd(list)
  (@houses.keys-list.map { |h| h['id'] }).each { |id| @houses.delete(id).remove }
  list.each_with_index do |h,i|
    house = @houses[h['id']]
    unless house
      house = document.create_element('section')
      mine = h['id'] == @me
      {'lamp'=>0,'me'=>mine ? 1 : 0}.each { |k,v| house[k] = v }
      house.append({'tag'=>'small','text'=>mine ? 'ty' : h['name'].size > 9 ? h['name'][0,8]+'…' : h['name']})
      house.on_click { send_data('op'=>'blink') } if mine
      @village.append(house)
      @houses[h['id']] = house
    end
    set(house,'spot',i)
  end
end

on_message do |m|
  case m['op']
  when 'hello'
    @start,@loop,@me,@show = m.values_at('start','loop','id','show')
    self.volume = @vol
    send_data('op'=>'watch','on'=>!document.hidden)
  when 'bill'
    @bill.concat(m['list'])
    @spans = @bill.group_by { |s| s['piece'] }.sort.map { |_,list| [list.first['at'],list.last['at']] }
    usher
  when 'part' then play(m['at'],m['notes']) unless document.hidden
  when 'show' then @show = m['show']
  when 'crowd' then crowd(m['list'])
  when 'blink'
    house = @houses[m['id']] and house['lamp'] = house['lamp']+1
  end
end
document.add_event_listener('visibilitychange') do
  next unless @start
  audio_stop
  @base = nil
  send_data('op'=>'watch','on'=>!document.hidden)
  usher
end
