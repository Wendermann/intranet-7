@log = []
@nodes = {}
@turn = 0
@more = false
@busy = false
@yard = document.get_element_by_id('yard')
@say = document.get_element_by_id('say')

def sheet(msg)
  node = document.create_element('p')
  node['seq'] = msg['seq']
  node['kind'] = msg['bot'] ? 'bot' : 'user'
  node['who'] = msg['bot'] || 9
  name = document.create_element('b')
  name.text_content = msg['who'].to_s
  node.append(name, document.create_element('br'), msg['text'].to_s)
  node
end

def show
  newest = @log.empty? ? 0 : @log.last['seq']
  @turn = newest if @turn > newest
  @turn = @log.first['seq'] if !@log.empty? && @turn < @log.first['seq']
  @yard['turn'] = @turn
  keep = @log.select { |m| (@turn - m['seq']).between?(-1, 8) }
  keep.each { |m| @nodes[m['seq']] ||= sheet(m) }
  (@nodes.keys - keep.map { |m| m['seq'] }).each { |seq| @nodes.delete(seq)&.remove }
  @yard.replace_children(*keep.map { |m| @nodes[m['seq']] })
  keep.each { |m| @nodes[m['seq']]['at'] = @turn - m['seq'] }
  if @more && !@busy && !@log.empty? && @turn <= @log.first['seq'] + 3
    @busy = true
    send_data('op'=>'older','before'=>@log.first['seq'])
  end
end

def take(list)
  list.each { |msg| @log << msg unless @log.any? { |m| m['seq'] == msg['seq'] } }
  @log.sort_by! { |m| m['seq'] }
end

def folk(list)
  names = Array(list).map { |r| r['name'] }.uniq
  document.get_element_by_id('folk').text_content =
    names.empty? ? 'Domofon milczy' : "W oknach: #{names.join(', ')}"
end

def lean(bot)
  @yard['lean'] = bot
  4.times do |i|
    document.get_element_by_id("bot#{i}")['open'] = i == bot ? 1 : 0
  end
end

def hang
  text = @say.value.to_s.strip
  return if text.empty?
  send_data('op'=>'say','text'=>text[0,140])
  @say.value = ''
end

on_message do |msg|
  next unless msg.is_a?(Hash)
  folk(msg['folk']) if msg['folk']
  case msg['op']
  when 'hello'
    take(Array(msg['log']))
    @more = msg['more']
    @turn = @log.empty? ? 0 : @log.last['seq']
    show
  when 'older'
    take(Array(msg['log']))
    @more = msg['more']
    @busy = false
    show
  when 'say'
    newest = @log.empty? || @turn >= @log.last['seq']
    take([msg['msg']])
    @turn = msg['msg']['seq'] if newest
    show
  when 'lean'
    lean(msg['bot'].to_i)
  when 'folk'
    folk(msg['folk'])
  end
end

def yank(dy)
  step = (dy / 70.0).round
  step = dy <=> 0 if step == 0 && dy.abs > 40
  @turn -= step
  show
end
@yard.add_event_listener('pull') do |event|
  event.stop_propagation
  yank(event.detail[:dy])
end
@yard.add_event_listener('wheel') do |event|
  event.stop_propagation
  @turn += event.detail[:dy] > 0 ? -1 : 1
  show
end
document.body.add_event_listener('pull') { |event| yank(event.detail[:dy]) }
document.body.add_event_listener('wheel') do |event|
  @turn += event.detail[:dy] > 0 ? -1 : 1
  show
end
document.add_event_listener('keydown') do |event|
  hang if event.key == 'Enter'
end
@say.add_event_listener('input') do
  value = @say.value.to_s
  @say.value = value[0,140] if value.size > 140
end
