%w[eye flame rune path shades sparks inscription].each { |id| instance_variable_set("@#{id}",document.get_element_by_id(id)) }
@machine = Exe.instantiate_streaming('krok.exe')
@cpu,@ram = @machine.exports,@machine.memory
def metric(*names) = names.map { |name| (@eye[name]*1000).round }
@cpu.bounds(*metric('left','right','back','front','gate','gate_width','gate_depth'))
@cpu.colonnade(*metric('posts','lamp','lamp_radius'))
@path.children.each { |p| @cpu.pair((p['z']*1000).round,(p['width']*1000).round) }
@eye.patch(first: @path.first_child['z'], stride: @path.children[1]['z']-@path.first_child['z'], rows: @path.children.size)
@cpu.start(*metric('x','z'))

@keys,@guests = {},{}
@mx = @my = @realm = @bar = 0
@near = nil
@mute = local_storage.fetch('mute',false)
@flame.canvas.palette = %w[none #d2220e #ff4320 #ff6d17 #ffb727 #fff0a0 #fffbea]
@rune.canvas.palette = %w[none #91372f #d2522e #ff8934 #ffd572 #fff29b #fffed5]
14.times { @sparks.append({'tag'=>'i'}) }
@inscription['mute'] = @mute ? 1 : 0

# Dwa tryby tej samej melodii. Poszczególnym wierszom na drodze odpowiadają dźwięki harfy.
SCALES = [[50,52,53,57,58,62,64],[50,52,54,57,59,62,66]]
def play(*notes)
  @eye.notes(nil,notes,hall: 0.63) unless @mute || document.hidden
end
def chord
  return if document.hidden || @mute
  scale = SCALES[@realm]
  root = [0,2,4,3][@bar%4]
  play([0,4.2,'wiolonczele',scale[root]-12,0.12,0.8,0.045,0.65],
       [0.3,3.8,'altowki',scale[root]+7,0.08,1.3,0.03,0.52],
       [1.5,2.1,@realm.zero? ? 'rog' : 'flet',scale[(@bar*3)%7]+12,0.07,0.5,0.02,0.56],
       [3.25,1.4,'harfa',scale[(@bar+1)%7]+12,0.16])
  @bar += 1
end
def read_stone(i)
  return if @near == i
  @near = i
  row = i == @path.children.size ? @rune : i < 0 ? nil : @path.children[i]
  line = row ? row[@realm.zero? ? 'hall' : 'grove'] : ''
  @inscription.patch(near: i, line:, gate: row == @rune ? 1 : 0)
  play([0,1.6,'harfa',SCALES[@realm][i]+12,0.34]) if row && row != @rune
end
def passage
  return unless @near == @path.children.size
  @realm = 1-@realm
  @eye.patch(realm: @realm)
  @cpu.start(0,0)
  @keys.clear
  @mx = @my = 0
  read_stone(-1)
  @guests.each_value { |g| show_guest(g) }
  @last_sent = nil
  audio_stop
  play(*SCALES[@realm].each_with_index.map { |n,i| [i*0.12,1.8,'harfa',n+12,0.38] })
end

# Dwie karty słyszą te same współrzędne w milimetrach. Tylko przy wejściu widać skok.
def show_guest(g)
  g[:node].patch(visible: @realm == g[:realm] ? 1 : 0)
end
on_message do |m|
  id = m['id']
  unless m.key?('realm')
    @guests.delete(id)&.fetch(:node)&.remove
    next
  end
  fresh = !@guests.key?(id)
  if fresh
    slot = ((0...8).to_a-@guests.values.map { |g| g[:slot] }).first
    next unless slot
    node = document.create_element('i')
    node['name'] = m['name']
    @shades.append(node)
    @guests[id] = {node:,slot:}
  end
  g = @guests[id]
  @cpu.arrive(g[:slot],m['x'],m['z'],fresh || g[:realm] != m['realm'] ? 1 : 0)
  g[:realm] = m['realm']
  show_guest(g)
end
def ghosts(ms,t)
  return if @guests.empty?
  base = @cpu.drift(ms,t)
  @guests.each_value do |g|
    next unless @realm == g[:realm]
    x,y,z = @ram.read(base+12*g[:slot],12).unpack('l<3')
    g[:node].patch(x: x/1000.0,y: y/1000.0,z: z/1000.0)
  end
end
def walk
  return if document.hidden
  t = performance.now.round
  ms = t-(@previous || t-16)
  @previous = t
  f = axis('W','S')+axis('UP','DOWN')
  dx = (@mx*2.7+ms*1.72*axis('RIGHT','LEFT')).round
  dy = (-@my*2.7).round
  @mx = @my = 0
  at = @cpu.advance(ms,f.clamp(-1,1),axis('D','A'),dx,dy)
  x,y,z,yaw,pitch,i = @ram.read(at,24).unpack('l<6')
  @eye.patch(x: x/1000.0,y: y/1000.0,z: z/1000.0,yaw: yaw/1000.0,pitch: pitch/1000.0)
  read_stone(i)
  ghosts(ms,t)
  if !@last_sent || (t-@last_sent >= 100 && @last_position != [x,z,@realm])
    send_data('realm'=>@realm,'x'=>x,'z'=>z)
    @last_position = [x,z,@realm]
    @last_sent = t
  end
end

def sky
  return if document.hidden
  now = Time.now
  at = @cpu.sky(now.hour*3600+now.min*60+now.sec)
  x,y,z = @ram.read(at,12).unpack('l<3')
  @eye.patch(sx: x/1000.0,sy: y/1000.0,sz: z/1000.0)
end
def fire
  return if document.hidden
  t = performance.now.round
  @ram.pixels(@cpu.flame(t/8),@flame.canvas)
  @ram.pixels(@cpu.sigil(t/35),@rune.canvas)
  at = @cpu.embers(t)
  @sparks.children.each_with_index do |node,j|
    x,y,z = @ram.read(at+j*12,12).unpack('l<3')
    node.patch(x: x/1000.0,y: y/1000.0,z: z/1000.0,base: @path.children[j/2]['z'])
  end
end
def axis(pos,neg) = @keys[pos].to_i-@keys[neg].to_i
def release
  @keys.clear
  @mx = @my = 0
end
@eye.on_click { @eye.request_pointer_lock }
document.add_event_listener('pointerlockchange') do
  @inscription.patch(locked: document.pointer_lock_element ? 1 : 0)
  release unless document.pointer_lock_element
end
document.add_event_listener('blur') { release }
document.add_event_listener('mousemove') do |e|
  next unless document.pointer_lock_element
  @mx += e.detail[:dx].to_f
  @my += e.detail[:dy].to_f
end
document.add_event_listener('keydown') do |event|
  key = event.key.to_s.upcase.delete_prefix('ARROW')
  next if @keys[key] || document.hidden
  @keys[key] = 1
  case key
  when 'E' then passage
  when 'M'
    @mute = !@mute
    local_storage['mute'] = @mute
    @inscription.patch(mute: @mute ? 1 : 0)
    @mute ? audio_stop : chord
  end
end
document.add_event_listener('keyup') { |e| @keys.delete(e.key.to_s.upcase.delete_prefix('ARROW')) }
document.add_event_listener('visibilitychange') do
  if document.hidden
    release
    send_data('away'=>true)
    audio_stop
  else
    @previous = @last_sent = nil
    sky
    chord
  end
end
sky
chord
set_interval(1000.0/60) { walk }
set_interval(96) { fire }
set_interval(4200) { chord }
set_interval(30_000) { sky }
