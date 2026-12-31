# Jeden długi sznur owinięty wokół kamienicy. Wiadomość wisi w stałym punkcie sznura,
# a `climb` (piętra) i `along` (droga wzdłuż sznura) mówią, co akurat widać z okna.
SPAN = 1130.0
ROOM = 770.0
DROP = 180.0
SHOWN = 3
@rows = {}
@nodes = {}
@seen = {}
@climb = 0.0
@along = SPAN
@tug = 0
@fresh = 0
@more = @busy = false
@yard = document.get_element_by_id('yard')
@line = document.get_element_by_id('line')
@say = document.get_element_by_id('say')
@tip = document.get_element_by_id('tip')
@advice = @tip.text_content

def top = @rows.keys.min || 0
def newest = @rows.keys.max || 0
# Najstarszy wczytany odcinek czeka w koszu, dopóki nie dojdą do niego wszystkie kartki.
def ready = @more && top < newest ? top+1 : top
def oldest = [ready+SHOWN-1,newest].min
def low = @climb-@along/SPAN
def home? = (newest-low).abs < 0.01

# Szerokość tekstu w emach, na oko, ale zawsze raczej za dużo niż za mało.
def ems(text)
  text.each_char.sum do |c|
    case c
    when /[ijltfr.,:;'|!() ]/ then 0.36
    when /[mwMW@%—]/ then 0.96
    when /[a-zżźćńółęąś\d]/ then 0.58
    when /[A-ZŻŹĆŃÓŁĘĄŚ?_-]/ then 0.7
    else 1.05
    end
  end
end

def cut(msg)
  text,name = msg['text'].to_s,msg['who'].to_s[0,18]
  pen = 16.0
  pen -= 1 while pen > 11 && ems(text)*pen/270 > 4.6
  wide = Math.sqrt(ems(text)*pen*pen*3.4).clamp((ems(name)*14+4).clamp(62,274),274)+26
  {'name'=>name,'text'=>text,'pen'=>pen,'wide'=>wide.round,
   # Koszulki gości mają rękawy, więc zajmują więcej sznura.
   'span'=>wide.round+(msg['bot'] ? 0 : 44),'seq'=>msg['seq'],'bot'=>msg['bot']}
end

def fits?(row,item) = row.sum { |i| i['span']+14 }+item['span'] <= ROOM

def add(msg,old)
  return if @seen[msg['seq']]
  @seen[msg['seq']] = true
  item = cut(msg)
  index = old ? top : newest
  index += old ? -1 : 1 if @rows[index] && !fits?(@rows[index],item)
  row = @rows[index] ||= []
  old ? row.unshift(item) : row.push(item)
  spread(index,row)
  item
end

# Pranie na jednym odcinku sznura wisi po równo, wyśrodkowane.
def spread(index,row)
  free = ROOM-row.sum { |i| i['span'] }
  gap = (free/(row.size+1)).clamp(14,64)
  x = (free-gap*(row.size-1)-ROOM)/2
  row.each do |item|
    item['at'] = (index*SPAN+x+item['span']/2.0).round(1)
    x += item['span']+gap
  end
end

def sheet(item)
  node = document.create_element('p')
  %w[seq wide pen].each { |key| node[key] = item[key] }
  node['fresh'] = true if item.delete('fresh')
  node['who'] = item['bot'] || 4+item['name'].sum%3
  name = document.create_element('b')
  name.text_content = item['name']
  node.append(name,document.create_element('br'),item['text'])
  node
end

def show
  keep = @rows.select { |index,_| index >= ready && (index-low).between?(-9,7) }.values.flatten
  gone = @nodes.keys-keep.map { |i| i['seq'] }
  gone.each { |seq| @nodes.delete(seq).remove }
  keep.each do |item|
    node = @nodes[item['seq']] ||= sheet(item).tap { |n| @line.append(n) }
    node['at'] = item['at'] if node['at'] != item['at']
  end
  @fresh = 0 if home?
  {'climb'=>@climb,'along'=>@along,'older'=>low-oldest,'newer'=>newest-low}.each do |key,value|
    @yard[key] = value.round(4)
  end
  @tip['away'] = !home?
  # W ciszy zegar strony zostaje w tyle i zaległe odliczania ruszają naraz; tykanie trzyma go na bieżąco.
  @tick = clear_interval(@tick) && nil if @tick && home?
  @tick ||= set_interval(90) {} unless home?
  @tip.text_content = home? ? @advice : @fresh > 0 ? "Nowe na dole: #{@fresh}" : 'Zjedź do najnowszych'
  older if @more && !@busy && low-top < 9
end

def older
  @busy = true
  send_data('op'=>'older','before'=>@rows[top].first['seq'])
end

# Ile całych pięter wynika z ruchu ręki: lekkie szarpnięcie też przewija o jedno.
def steps(moved,push) = (moved.abs+1-push).floor*(moved <=> 0)

def pull(dx,dy,held,vx = 0,vy = 0)
  stop
  @from ||= [@climb.round,(@along/SPAN).round]
  # Sznur puszczony w ruchu jedzie dalej: prędkość podzielona przez 9 to droga hamowania sceny.
  dx,dy = dx+(vx.to_f/9).clamp(-600,600),dy+(vy.to_f/9).clamp(-500,500)
  @climb = (@climb-dy/DROP).clamp(oldest+@along/SPAN,newest+@along/SPAN)
  @along = (@along+dx).clamp((@climb-newest)*SPAN,(@climb-oldest)*SPAN)
  @tug += 1
  @yard['tug'] = @tug
  return show if held
  rows,laps = @climb-@from[0],@along/SPAN-@from[1]
  flat = laps.abs*SPAN > rows.abs*DROP
  laps = @from[1]+steps(laps,flat ? 0.08 : 0.5)
  rows = @from[0]+steps(rows,flat ? 0.5 : 0.12)
  @from = nil
  rest = (rows-laps).clamp(oldest,newest)
  flat ? laps = rows-rest : rows = rest+laps
  @climb,@along = rows.to_f,laps*SPAN
  show
end

def ride(rows)
  @climb = (low+rows).round.clamp(oldest,newest)+(@along/SPAN).round.to_f
  show
end

# Daleka droga na dół idzie po kilka pięter, żeby pranie zdążyło przejechać przed oczami.
def home
  stop
  @wind = set_interval(80) { home? ? stop : ride(((newest-low)/5.0).ceil.clamp(1,6)) }
end

def stop
  clear_interval(@wind) if @wind
  @wind = nil
end

def folk(list)
  names = Array(list).map { |r| r['name'].to_s[0,14] }.uniq
  rest = names.size-4
  names = names.first(4)+(rest > 0 ? ["#{rest} w głębi"] : [])
  document.get_element_by_id('folk').text_content =
    names.empty? ? 'Domofon milczy' : "Na podwórku: #{names.join(', ')}"
end

def lean(bot)
  4.times { |i| document.get_element_by_id("bot#{i}")['open'] = i == bot ? 1 : 0 }
end

def hang
  text = @say.value.to_s.strip
  return if text.empty?
  home
  send_data('op'=>'say','text'=>text[0,140])
  @say.value = ''
  document.get_element_by_id('left').text_content = ''
end

on_message do |msg|
  next unless msg.is_a?(Hash)
  folk(msg['folk']) if msg['folk']
  case msg['op']
  when 'hello'
    Array(msg['log']).reverse_each { |m| add(m,true) }
    @more,@busy = msg['more'],msg['left'].to_i > 0
    # Sznur zatrzymuje się po jednym obiegu i przywozi najnowsze pranie.
    @along = 0.0
    @climb = newest.to_f
    show
  when 'older'
    Array(msg['log']).reverse_each { |m| add(m,true) }
    @more,@busy = msg['more'],msg['left'].to_i > 0
    show
  when 'say'
    follow = home?
    item = add(msg['msg'],false)
    next unless item
    follow ? item['fresh'] = true : @fresh += 1
    @climb = newest+@along/SPAN if follow && @from.nil?
    show
  when 'lean'
    lean(msg['bot'].to_i)
  end
end

@yard.add_event_listener('pull') do |event|
  event.stop_propagation
  pull(*event.detail.values_at(:dx,:dy,:held,:vx,:vy))
end
document.add_event_listener('keydown') do |event|
  case event.key
  when 'Enter' then hang
  when 'Up','Down','PageUp','PageDown'
    stop
    ride((event.key.end_with?('Up') ? -1 : 1)*(event.key.start_with?('Page') ? SHOWN : 1))
  end
end
@say.add_event_listener('input') do
  value = @say.value.to_s
  @say.value = value[0,140] if value.size > 140
  left = [140-value.size,0].max
  document.get_element_by_id('left').text_content = left > 28 ? '' : "jeszcze #{left}, czyli #{left.to_s(7)}₇"
end
