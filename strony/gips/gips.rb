# Gips to rozwinięty pas: `x` wzdłuż łydki, `s` dookoła niej (w dół nowsze, w górę starsze).
# Każdy podpis dostaje własną ramkę wciśniętą między sąsiednie, a okno wpisuje w nią pismo.
WIDE = 456
CELL = 8
FRONT = 300
@down = Array.new(WIDE/CELL,0.0)
@up = Array.new(WIDE/CELL,0.0)
@entries = {}
@nodes = {}
@turn = 0.0
@tug = @ink = @fresh = 0
@more = @busy = false
@cast = document.get_element_by_id('cast')
@note = document.get_element_by_id('note')
@sign = document.get_element_by_id('sign')
@hint = document.get_element_by_id('hint')
@advice = @hint.text_content

def bottom = @down.max
def top = @up.min
# Koniec historii; w trakcie pisania jest nim miejsce, w którym powstaje podpis.
def last = @spot || (bottom-top < FRONT ? (bottom+top)/2 : bottom-FRONT/3)
def first = [top+FRONT/3,last].min
def home? = (last-@turn).abs < 1

# Stały „przypadek" wpisu, od 0 do 1.
def luck(seq,n) = (Math.sin(seq*12.9898+n*78.233)*43_758.5453) % 1

def reach(text)
  text.each_char.sum do |c|
    case c
    when /[ijl.,:;'!|() ]/ then 0.45
    when /[mwMW—%@]/ then 1.12
    when /[a-zżźćńółęąś\d]/ then 0.78
    else 0.95
    end
  end
end

# Krótkie napisy są wielkie, długie drobniejsze. Ramki lekko się przekrzywiają.
def frame(entry)
  seq,text = entry['seq'],entry['text'].to_s.strip
  name = ['– %s','%s','/ %s /'][seq%3] % entry['name'].to_s.strip
  pen = (21-text.size*0.14).clamp(13,20)+3.5*luck(seq,1)
  wide = Math.sqrt(reach(text)*pen*pen*(2.6+2.6*luck(seq,2))).clamp(64,290)
  longest = text.split.map { |w| reach(w) }.max.to_f*pen
  wide = [wide,[longest+4,300].min].max
  rows = (reach(text)*pen/wide*1.12).ceil
  high = rows*pen*1.62
  mark = pen.clamp(13.5,17)
  long = [reach(name)*mark+4,WIDE*0.7].min
  box = [wide,long].max
  tilt = (luck(seq,3)-0.5)*0.22
  sin,cos = Math.sin(tilt.abs),Math.cos(tilt)
  total = high+mark*1.5
  {'text'=>text,'name'=>name,'wide'=>wide,'high'=>high,'long'=>long,'mark'=>mark*1.62,'tilt'=>tilt,
   'side'=>(box-long)/2*(luck(seq,4) < 0.7 ? 1 : -1),'total'=>total,
   'bw'=>[box*cos+total*sin+12,WIDE].min,'bh'=>total*cos+box*sin+7}
end

# Najniższe wolne miejsce na zapisanym brzegu, dosunięte do sąsiada z lewej albo z prawej.
def spot(entry,item,edge,sign)
  cells = (item['bw']/CELL).ceil.clamp(1,edge.size)
  levels = (0..edge.size-cells).map { |i| edge[i,cells].map { |v| v*sign }.max }
  best = levels.min
  picks = levels.each_index.select { |i| levels[i] <= best+9 }
  at = luck(entry['seq'],5) < 0.5 ? picks.first : picks.last
  [at,cells,levels[at]]
end

def press(entry,edge,sign)
  item = frame(entry)
  at,cells,level = spot(entry,item,edge,sign)
  edge.fill((level+item['bh'])*sign,at,cells)
  item.merge('x'=>(at+cells/2.0)*CELL-WIDE/2,'s'=>sign*(level+item['bh']/2),'ink'=>entry['ink'].to_i%4)
end

def take(list,sign)
  list = list.reject { |e| @entries[e['seq']] }.sort_by { |e| e['seq']*sign }
  list.each { |e| @entries[e['seq']] = press(e,sign > 0 ? @down : @up,sign) }
end

SHAPE = %w[x s wide high long mark tilt side total ink]
def row(item,id = nil)
  node = document.create_element('p')
  node.id = id if id
  text = document.create_element('span')
  text.text_content = item['text']
  name = document.create_element('b')
  name.text_content = item['name']
  node.append(text,name)
  shape(node,item)
end
def shape(node,item)
  SHAPE.each { |key| node[key] = item[key].round(3) }
  node
end

def show
  @turn = @turn.clamp(first,last)
  keep = @entries.select { |_,item| (item['s']-@turn).abs < 760 }
  (@nodes.keys-keep.keys).each { |seq| @nodes.delete(seq).remove }
  keep.each do |seq,item|
    next if @nodes[seq]
    node = @nodes[seq] = row(item)
    %w[fresh wet].each { |key| node[key] = true if item.delete(key) }
    @cast.append(node)
  end
  {'turn'=>@turn,'older'=>@turn-first,'newer'=>last-@turn}.each { |key,value| @cast[key] = value.round(2) }
  @fresh = 0 if home?
  @hint['away'] = !home?
  @hint.text_content = home? ? @advice : @fresh > 0 ? "Nowe podpisy: #{@fresh}. Wróć do nich" : 'Wróć do najnowszych podpisów'
  older if @more && !@busy && @turn-top < 1500
end

def older
  @busy = true
  send_data('op'=>'older','before'=>@entries.keys.min)
end

def home
  @turn = last
  show
end

# Podgląd na gipsie: dokładnie tam, gdzie trafi podpis.
def draft
  text = @note.value.to_s.strip
  @note['tight'] = reach(text) > 76
  @draft&.remove
  had,@draft,@spot = @draft,nil,nil
  return had && home if text.empty?
  entry = {'seq'=>@entries.keys.max.to_i+1,'name'=>@sign.value.to_s,'text'=>text,'ink'=>@ink}
  item = press(entry,@down.dup,1)
  @cast.append(@draft = row(item,'draft'))
  @spot = item['s']
  home
end

def pick(n)
  @ink = n.to_i % 4
  4.times { |i| document.get_element_by_id("ink#{i}")['chosen'] = i == @ink }
  draft
end

def tell(text) = document.get_element_by_id('notice').text_content = text

def blow
  send_data('op'=>'sign','name'=>@sign.value.to_s,'text'=>@note.value.to_s,'ink'=>@ink)
end

on_message do |msg|
  next unless msg.is_a?(Hash)
  if msg['total']
    document.get_element_by_id('tally').text_content = "Podpisów: #{msg['total']}, czyli #{msg['total'].to_s(7)}₇"
  end
  if msg['here']
    names = msg['here'].map { |h| h['name'].to_s[0,12] }.uniq
    more = names.size > 3 ? " i #{names.size-3} dalej" : ''
    document.get_element_by_id('bedside').text_content = "Przy łóżku: #{names.first(3).join(', ')}#{more}"
  end
  case msg['op']
  when 'hello'
    take(Array(msg['entries']),-1)
    @more,@busy = msg['more'],msg['left'].to_i > 0
    @sign.value = msg['you'].to_s[0,21] if @sign.value.to_s.empty?
    @turn = last
    show
  when 'older'
    stay = home?
    take(Array(msg['entries']),-1)
    @more,@busy = msg['more'],msg['left'].to_i > 0
    stay ? home : show
  when 'add'
    entry = msg['entry']
    mine = entry['device'] == navigator.device
    follow = home? || mine
    take([entry],1)
    if mine
      @note.value = ''
      tell('Schnie. Za siedem sekund marker znowu pisze.')
    end
    # Cudzy podpis pisze się na oczach, własny już stoi na gipsie i tylko schnie.
    follow ? @entries[entry['seq']][mine ? 'wet' : 'fresh'] = true : @fresh += 1
    draft
    follow ? home : show
  when 'deny'
    tell(msg['why'].to_s)
  end
end

@cast.add_event_listener('pull') do |event|
  event.stop_propagation
  # Puszczony w ruchu obraca się dalej: prędkość podzielona przez 9 to droga hamowania sceny.
  @turn -= event.detail[:dy]+(event.detail[:vy].to_f/9).clamp(-500,500)
  @cast['tug'] = @tug += 1
  show
end
document.add_event_listener('keydown') do |event|
  case event.key
  when 'Enter' then blow
  when 'Up','Down','PageUp','PageDown'
    @turn += (event.key.end_with?('Up') ? -1 : 1)*(event.key.start_with?('Page') ? 240 : 70)
    show
  end
end
{@note=>98,@sign=>21}.each do |field,limit|
  field.add_event_listener('input') do
    value = field.value.to_s
    field.value = value[0,limit] if value.size > limit
    draft
  end
end
pick(0)
