@entries = []
@nodes = {}
@turn = 0
@ink = 0
@more = false
@busy = false
@cast = document.get_element_by_id('cast')
@note = document.get_element_by_id('note')
@sign = document.get_element_by_id('sign')

def clip(node, limit)
  value = node.value.to_s
  node.value = value[0, limit] if value.size > limit
end

def row(entry)
  node = document.create_element('p')
  node['seq'] = entry['seq']
  node['ink'] = entry['ink']
  name = document.create_element('b')
  name.text_content = entry['name'].to_s+' — '
  text = document.create_element('span')
  text.text_content = entry['text'].to_s
  node.append(name, text)
  node
end

def want_older
  return if @busy || !@more || @entries.empty?
  oldest = @entries.first['seq']
  return unless @turn <= @entries.first['seq'] + 2
  @busy = true
  send_data('op'=>'older','before'=>oldest)
end

def show
  return if @entries.empty? && @turn == 0 && @nodes.empty?
  newest = @entries.empty? ? 0 : @entries.last['seq']
  @turn = 0 if @turn < 0
  @turn = newest + 1 if newest > 0 && @turn > newest + 1
  @cast['turn'] = @turn
  keep = @entries.select { |e| (e['seq'] - @turn).between?(-5, 1) }
  keep.each { |e| @nodes[e['seq']] ||= row(e) }
  gone = @nodes.keys - keep.map { |e| e['seq'] }
  gone.each { |seq| @nodes.delete(seq)&.remove }
  @cast.replace_children(*keep.map { |e| @nodes[e['seq']] })
  keep.each { |e| @nodes[e['seq']]['at'] = e['seq'] }
  document.get_element_by_id('tally').text_content =
    "Podpisów: #{@total || @entries.size}"
  names = Array(@here).map { |h| h['name'] }.uniq
  document.get_element_by_id('bedside').text_content =
    names.empty? ? 'Przy łóżku na razie cisza' : "Przy łóżku: #{names.join(', ')}"
  want_older
end

def turn_by(delta)
  @turn = (@turn + delta).round(2)
  show
end

def pick(n)
  @ink = n.to_i % 4
  %w[ink0 ink1 ink2 ink3].each_with_index do |id, i|
    document.get_element_by_id(id)['chosen'] = i == @ink
  end
end

def blow
  clip(@note, 98)
  clip(@sign, 21)
  send_data('op'=>'sign','name'=>@sign.value.to_s,'text'=>@note.value.to_s,'ink'=>@ink)
end

def take(list)
  list.each do |entry|
    next if @entries.any? { |e| e['seq'] == entry['seq'] }
    @entries << entry
  end
  @entries.sort_by! { |e| e['seq'] }
end

on_message do |msg|
  next unless msg.is_a?(Hash)
  @total = msg['total'] if msg['total']
  @here = msg['here'] if msg['here']
  case msg['op']
  when 'hello'
    take(Array(msg['entries']))
    @more = msg['more']
    @turn = @entries.empty? ? 0 : @entries.last['seq'] + 1
    @sign.value = msg['you'].to_s[0, 21] if @sign.value.to_s.empty?
    show
  when 'older'
    take(Array(msg['entries']))
    @more = msg['more']
    @busy = false
    show
  when 'add'
    entry = msg['entry']
    newest = @entries.empty? || @turn >= @entries.last['seq']
    take([entry])
    @turn = entry['seq'] + 1 if newest
    if entry['device'] == navigator.device
      @note.value = ''
      document.get_element_by_id('notice').text_content = 'Atrament przysycha. Można czytać.'
    end
    show
  when 'here'
    show
  when 'deny'
    document.get_element_by_id('notice').text_content = msg['why'].to_s
  end
end

@cast.add_event_listener('pull') do |event|
  event.stop_propagation
  turn_by(event.detail[:dy] / 90.0)
end
@cast.add_event_listener('wheel') do |event|
  event.stop_propagation
  turn_by(event.detail[:dy] > 0 ? -0.35 : 0.35)
end
document.body.add_event_listener('pull') do |event|
  turn_by(event.detail[:dy] / 90.0)
end
document.body.add_event_listener('wheel') do |event|
  turn_by(event.detail[:dy] > 0 ? -0.35 : 0.35)
end
document.add_event_listener('keydown') do |event|
  case event.key
  when 'Up' then turn_by(1)
  when 'Down' then turn_by(-1)
  when 'Enter' then blow
  end
end
@note.add_event_listener('input') { clip(@note, 98) }
@sign.add_event_listener('input') { clip(@sign, 21) }
pick(0)
