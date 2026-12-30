SLOT = 171.5
LOOP = 2401.0
@places = []
@cases = {}
@turn = 0
@quiet = 0
@front = local_storage['last']
@belt = document.get_element_by_id('belt')

def current = @places[@turn % @places.size]
def touched = @quiet = performance.now+21_000

# Najkrótszą drogą po pętli do walizki o danym numerze.
def turn_to(index)
  size = @places.size
  delta = (index-@turn) % size
  delta -= size if delta > size/2
  @turn += delta
  show
end

def show
  place = current
  @front = place['url']
  @belt['turn'] = @turn
  @cases.each do |url,node|
    front = url == @front
    next if node['front'] == front
    node['front'] = front
    front ? node.add_event_listener('pull',@take) : node.remove_event_listener('pull',@take)
  end
  ring = @places.select { |p| p['ring'] }
  number = ring.index(place)
  gate = number ? "#{(number+1).to_s(7)} z #{ring.size.to_s(7)}" : 'poza'
  rows = [['h1',place['title'][0,34]],['p',place['description'][0,150]],
          ['small',"#{place['url']}      #{place['address']}"],['b',gate]]
  board = document.get_element_by_id('board')
  board.replace_children(*rows.map { |tag,text| {'tag'=>tag,'text'=>text} })
end

def enter
  return if @places.empty?
  local_storage['last'] = @front
  location.assign(@front) unless current['here']
end

# „Dalej” i „wstecz” omijają walizki bez żółtej wstążki, czyli spoza webringu.
def ride(step)
  touched
  size = @places.size
  index = (1..size).map { |i| (@turn+i*step) % size }.find { |i| @places[i]['ring'] } if size > 0
  turn_to(index) if index
end

def ride_random
  touched
  pick = @places.select { |p| p['ring'] && p != current }.sample
  turn_to(@places.index(pick)) if pick
end

@take = lambda do |event|
  event.stop_propagation
  dx,dy = event.detail.values_at(:dx,:dy)
  touched
  dy.abs > 60 && dy.abs > dx.abs ? enter : slide(dx)
end

def slide(pull)
  shift = (pull/@belt['gap']).round
  shift = pull <=> 0 if shift == 0 && pull.abs > 50
  turn_to((@turn-shift) % @places.size)
end

def add_case(place)
  node = document.create_element('p')
  title = place['title']
  node.text_content = title.size > 25 ? title[0,24]+'…' : title
  node.on_click do
    touched
    url = place['url']
    url == @front ? enter : turn_to(@places.index { |p| p['url'] == url })
  end
  @belt.append(node)
  node
end

discover do |places|
  networks = places.map { |p| p['network'] }.uniq
  laps = @places.empty? ? 0 : @turn.div(@places.size)
  @places = places
  gone = @cases.keys-places.map { |p| p['url'] }
  gone.each { |url| @cases.delete(url).remove }
  places.each_with_index do |place,i|
    node = @cases[place['url']] ||= add_case(place)
    node['at'] = i
    node['kind'] = place['word'].sum % 3
    node['hue'] = place['network'].sum % 5
    node['ring'] = place['ring'] == true
  end
  next if places.empty?
  round = [LOOP,places.size*SLOT].max
  @belt['round'] = round
  @belt['gap'] = round/places.size
  @turn = laps*places.size+(places.index { |p| p['url'] == @front } || 0)
  many = places.size
  document.get_element_by_id('count').text_content =
    "Miejsc: #{many}, siódemkowo #{many.to_s(7)}. Sieci: #{networks.join(', ')}"
  show
end

document.body.add_event_listener('pull') do |event|
  next if @places.empty?
  touched
  slide(event.detail[:dx])
end
document.body.add_event_listener('wheel') do |event|
  touched
  @spin = @spin.to_f+event.detail[:dy]
  next if @spin.abs < 40 || @places.empty?
  turn_to((@turn+(@spin > 0 ? -1 : 1)) % @places.size)
  @spin = 0
end
document.add_event_listener('keydown') do |event|
  case event.key
  when 'Left' then ride(-1)
  when 'Right' then ride(1)
  when 'Enter' then enter
  end
end
set_interval(7000) do
  next if document.hidden || @places.size < 2 || performance.now < @quiet
  turn_to((@turn+1) % @places.size)
end
