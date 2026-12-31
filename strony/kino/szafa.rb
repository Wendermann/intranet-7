# Widz: taśma przychodzi porcjami, a każda klatka i nuta ma swoją godzinę na zegarze kabiny.
%w[hall bills sheet notice coats tape zip crowd].each { |id| instance_variable_set("@#{id}",document.get_element_by_id(id)) }
@vol = local_storage.fetch('vol',4)
@loud = [@vol,2].max
@reel = []
@score = []
@moths = {}
@bubble = 0

def tv = @zero.to_f+performance.origin+performance.now
def on? = @zero && !document.hidden

# ── Dźwięk na wspólnej osi czasu ──────────────────────────────────────────────────
def silence
  audio_stop
  @base = nil
end
def sound(at,notes)
  return if @vol.zero? || !on?
  unless @base
    @base = tv
    @zip.notes(1.5,[])
  end
  soon = (tv-@base)/1000+0.15
  start = (at-@base)/1000-soon
  gain = 0.62*(@vol/6.0)**1.3
  list = notes.filter_map { |s,d,who,pitch,g| [(start+s).round(3),d,who,pitch,(g*gain).round(4)] if start+s >= 0 }
  @zip.notes(soon.round(4),list,title: 'Kino Ćma') unless list.empty?
end
def tap(*notes) = @vol > 0 && on? && @zip.notes(nil,notes.map { |s,d,who,p,g| [s,d,who,p,g*(@vol/6.0)**1.3] })
def volume=(value)
  @vol = value.clamp(0,6)
  @loud = @vol if @vol > 0
  local_storage['vol'] = @vol
  @zip['vol'] = @vol
  @zip.first_child.text_content = @vol.zero? ? 'Zapięte, cicho' : "Głośność #{@vol} z 6"
  silence
  @score.each { |at,notes| sound(at,notes) }
end
@zip.add_event_listener('pull') do |event|
  next if event.detail[:held]
  step = (-event.detail[:dy]/52.0).round
  self.volume = @vol+(step.zero? ? (event.detail[:dy] < 0 ? 1 : -1) : step)
  tap(*5.times.map { |i| [i*0.03,0.04,'skrzypce_spic',88+i,0.12] })
end
@zip.on_click { self.volume = @vol.zero? ? @loud : 0 }

# ── Obraz ─────────────────────────────────────────────────────────────────────────
WHITE = %w[#f6eedc]*7
def blank = @sheet.view.emit('frame',node: @sheet.uid,w: 320,h: 180,px: 'A'*28_800,palette: WHITE)
def wind(part)
  size = part[:data].bytesize
  exe = @x.exports
  @x.memory.write(exe.reel,part[:data])
  frames = [((tv-part[:at])/80).floor+1,6].min
  while part[:done] < frames
    part[:next] = exe.advance(part[:next],size)
    return part[:done] = 6 if part[:next] < 0
    part[:done] += 1
  end
end
def paint
  due = @reel.take_while { |part| part[:at] <= tv }
  return if due.empty?
  due.each { |part| wind(part) if part[:done] < 6 }
  part = due.last
  @reel.shift(due.size-1) if due.size > 1
  number = (part[:at]/80).round+part[:done]
  return if number == @shown || tv > part[:at]+900
  @shown = number
  inks = @x.memory.read(@x.exports.inks,21).unpack('H6'*7).map { |c| "##{c}" }
  @sheet.view.emit('frame',node: @sheet.uid,w: 320,h: 180,px: @x.memory.read(@x.exports.show(number),28_800),palette: inks)
end
# Klatki trzymają się siatki 80 ms. W przerwie i na ukrytej karcie projektor stoi.
def roll
  return if @rolling || !on? || !@x
  @rolling = true
  wait = @reel.empty? ? 240 : 80-tv % 80+1
  set_timeout(wait) do
    @rolling = false
    paint if on?
    roll
  end
end
def renew(old,children = [],**fields)
  node = document.create_element('section')
  {id: old.id,pointer: 'none',**fields}.each { |k,v| node[k] = v }
  node.append(*children)
  old.replace_with(node)
  node
end

# ── Seans: palta, światło, zapowiedzi ─────────────────────────────────────────────
def curtain(open,since)
  return if @open == open
  late = @open.nil? ? 9 : [(tv-since)/1000,0].max.round(2)
  @coats = renew(@coats,[],from: open ? 0 : 1,to: open ? 1 : 0,late:)
  @open = open
end
def wait_text(ms)
  s = ms/1000
  s > 50 ? "za #{(s/60.0).ceil} min" : "za #{[(s/10.0).ceil*10,10].max} s"
end
def set(node,text) = node.text_content == text || node.text_content = text
def usher
  return unless on? && @bill
  now = tv
  curtain(now > @bill['lead']-1400 && now < @bill['stop']+300,now)
  running = now.between?(@bill['lead'],@bill['stop'])
  if @running && !running
    @reel.clear
    blank
  end
  @running = running
  lit = running ? 1 : 0
  @hall['lit'] = lit unless @hall['lit'] == lit
  @bills['now'] = @bill['now'] unless @bills['now'] == @bill['now']
  @bills.children.zip(@bill['list']) do |tag,show|
    playing = now > show['at'] && now < @bill['stop'] && show['title'] == @bill['list'][@bill['now']]['title']
    left = show['at']-now
    left += @bill['list'].size*60_000 if left < 0 && !playing
    set(tag.last_child,playing ? 'właśnie leci' : now.between?(@bill['lead'],@bill['roll']) && left < 7000 ? 'gasną światła' : wait_text(left))
  end
  title = @bill['list'][@bill['now']]['title']
  note = now < @bill['roll'] ? "Za chwilę: #{title}" : 'Koniec. Dziękujemy za skrzydła.'
  set(@notice.first_child,running ? '' : note)
end
set_interval(500) { usher }

def caption(from,to,text) = @tape = renew(@tape,[{'tag'=>'p','text'=>text}],late: ((tv-from)/1000.0).round(2),long: (to-from)/1000.0)

# ── Widownia ──────────────────────────────────────────────────────────────────────
def crowd(list)
  gone = @moths.keys-list.map { |m| m['id'] }
  gone.each { |id| @moths.delete(id).remove }
  list.each do |m|
    node = @moths[m['id']]
    unless node
      node = document.create_element('section')
      {tone: m['tone'],me: m['id'] == @me ? 1 : 0,claps: 0}.each { |k,v| node[k] = v }
      node['pointer'] = 'none' unless m['id'] == @me
      name = m['id'] == @me ? 'ty' : m['name']
      node.append({'tag'=>'small','text'=>name,'wide'=>name.size*8+18})
      @crowd.append(node)
      @moths[m['id']] = node
      wire(node) if m['id'] == @me
    end
    node['x'],node['y'] = m['x'],m['y']
  end
end
def wire(node)
  node.add_event_listener('pull') do |event|
    d = event.detail
    x,y = node['x']+d[:dx],node['y']+d[:dy]
    node['x'],node['y'] = x,y if d[:held]
    # Płytka dotykowa śle porcje; do kabiny leci dopiero całe przesunięcie.
    send_data('op'=>'fly','x'=>x,'y'=>y) unless d[:held]
  end
  node.on_click { send_data('op'=>'flap') }
end
@hall.on_click { |event| send_data('op'=>'fly','x'=>event.x-600,'y'=>event.y-340) }
def flutter(id)
  node = @moths[id] or return
  node['claps'] += 1
  tap(*4.times.map { |i| [i*0.07,0.05,'altowki',60+(id*5+i*3) % 14,0.2] }) if id > 0
end
def speak(id,text)
  node = @moths[id] or return
  @moths.each_value { |m| m.last_child.remove if m.children.size > 1 }
  node.append({'tag'=>'p','text'=>text,'wide'=>text.size*8+22})
  mine = @bubble += 1
  set_timeout(1500+text.size*50) { node.last_child.remove if mine == @bubble && node.children.size > 1 }
end
document.add_event_listener('keydown') do |event|
  me = @moths[@me]
  step = {'Left'=>[-84,0],'Right'=>[84,0],'Up'=>[0,-74],'Down'=>[0,74]}[event.key]
  if step && me then send_data('op'=>'fly','x'=>me['x']+step[0],'y'=>me['y']+step[1])
  elsif [' ','Space'].include?(event.key) then send_data('op'=>'flap')
  elsif %w[M m].include?(event.key) then self.volume = @vol.zero? ? @loud : 0
  elsif event.key.match?(/\A[0-6]\z/) then self.volume = event.key.to_i
  end
end

on_message do |m|
  case m['op']
  when 'hello'
    @zero,@me = m.values_at('zero','id')
    send_data('op'=>'watch','on'=>!document.hidden)
  when 'bill'
    @bill = m
    usher
  when 'line' then caption(m['from'],m['to'],m['text'])
  when 'reel'
    if m['data']
      @reel << {at: m['at'],data: m['data'].unpack1('m0'),done: 0,next: 0}
      roll
    end
    if m['notes']
      @score.reject! { |at,_| at+3000 < tv }
      @score << [m['at'],m['notes']]
      sound(m['at'],m['notes'])
    end
    m['lines']&.each { |from,to,text| set_timeout([from-tv,0].max) { caption(from,to,text) if on? } }
    m['cues']&.each { |who,text| set_timeout([m['at']-tv,0].max) { text ? speak(-1-who,text) : flutter(-1-who) if on? } }
  when 'crowd' then crowd(m['list'])
  when 'flap' then flutter(m['id'])
  when 'say' then speak(m['id'],m['text'])
  end
end
Exe.instantiate_streaming('projektor.exe') { |program| @x = program }
blank
self.volume = @vol

document.add_event_listener('visibilitychange') do
  next unless @zero
  silence
  @score = []
  @reel = []
  send_data('op'=>'watch','on'=>!document.hidden)
  roll
end
