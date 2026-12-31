require_relative 'dom'
require_relative 'exe'

module Scripts
  FORBIDDEN = %i[exit! exit abort exec fork _fork system ` spawn kill].freeze
  PROCESS_API = [Kernel,Kernel.singleton_class,Process.singleton_class].freeze
  TIMERS = %i[set_timeout set_interval clear_timeout clear_interval request_animation_frame
              cancel_animation_frame on_message].freeze

  # Binding musi powstać w metodzie zdefiniowanej leksykalnie w nowej klasie.
  # Samo instance_eval z blokiem zachowałoby zakres stałych silnika.
  def context(api)
    engine = self
    klass = Class.new
    (TIMERS+api).each do |name|
      klass.define_method(name) { |*a,**kw,&fn| engine.public_send(name,*a,**kw,&fn) }
    end
    klass.class_eval('def script_binding; binding; end')
    @scope = klass.new.script_binding
    @guard = TracePoint.new(:call,:c_call) do |call|
      if FORBIDDEN.include?(call.method_id) && PROCESS_API.include?(call.defined_class)
        raise "Niedozwolona operacja procesu: #{call.method_id}"
      end
    end
  end

  WRITE_KEY = :intranet_stream_outbox
  WRITE_MSGS = 128
  WRITE_BYTES = 256 * 1024
  WRITE_LIMIT = 'Przekroczono limit wysyłanych wiadomości'

  def self.string_bytes(value, budget, depth = 0, seen = nil)
    raise 'Zbyt głębokie zagnieżdżenie danych' if depth > 64
    case value
    when String
      n = value.bytesize + 8
      n > budget ? budget + 1 : n
    when Array
      seen ||= {}
      raise 'Cykliczna struktura danych' if seen[value.object_id]
      seen[value.object_id] = true
      total = 0
      value.each do |item|
        total += 8
        return total if total > budget
        total += string_bytes(item, budget - total, depth + 1, seen)
        return total if total > budget
      end
      seen.delete(value.object_id)
      total
    when Hash
      seen ||= {}
      raise 'Cykliczna struktura danych' if seen[value.object_id]
      seen[value.object_id] = true
      total = 0
      value.each do |k,v|
        total += 8
        return total if total > budget
        total += string_bytes(k, budget - total, depth + 1, seen)
        return total if total > budget
        total += string_bytes(v, budget - total, depth + 1, seen)
        return total if total > budget
      end
      seen.delete(value.object_id)
      total
    when Integer
      n = [value.to_s.bytesize, 8].max
      n > budget ? budget + 1 : n
    else
      8 > budget ? budget + 1 : 8
    end
  end

  def self.snapshot(value)
    case value
    when Hash then value.to_h { |k,v| [k, snapshot(v)] }
    when Array then value.map { |v| snapshot(v) }
    when String then value.dup
    else value
    end
  end

  def self.defer_write(stream,dir,value)
    box = Thread.current[WRITE_KEY]
    return false unless box
    raise WRITE_LIMIT if box[:msgs] >= WRITE_MSGS
    room = WRITE_BYTES - box[:bytes]
    n = string_bytes(value, room)
    raise WRITE_LIMIT if n > room
    raise WRITE_LIMIT if stream.waiting(dir) >= Stream::WAITING
    box[:msgs] += 1
    box[:bytes] += n
    box[:items] << [stream,dir,snapshot(value)]
    true
  end

  def self.flush_writes
    box = Thread.current[WRITE_KEY]
    Thread.current[WRITE_KEY] = nil
    box&.[](:items)&.each { |stream,dir,value| stream.write_now(dir,value) }
  end

  def run
    # discover i podobne API wołają skrypt z wnętrza już działającego run.
    # TracePoint z target_thread nie da się włączyć drugi raz; limit czasu zostaje ten zewnętrzny.
    return yield if @guard.enabled?
    outer = Thread.current[WRITE_KEY]
    Thread.current[WRITE_KEY] = {msgs: 0, bytes: 0, items: []} unless outer
    begin
      Timeout.timeout(0.15) { @guard.enable(target_thread: Thread.current) { yield } }
    rescue Timeout::Error
      error('Przekroczono limit czasu skryptu')
    rescue StandardError, ScriptError, SystemStackError, SystemExit => e
      error("#{e.class}: #{e.message}")
      nil
    ensure
      Scripts.flush_writes unless outer
    end
  end

  def schedule(ms,repeat,&block)
    id = @timer_id = @timer_id.to_i + 1
    tick = proc do
      next unless @timers[id]
      run(&block)
      if repeat && @timers[id]
        wait = ms
        # Zaległe odpalenia zlewają się w jedno, jak w przeglądarkach.
        if @clock.limit && @clock.now + ms <= @clock.limit
          wait = @clock.limit - @clock.now + ms
        end
        @timers[id] = @clock.after(wait,&tick)
      else
        @timers.delete(id)
      end
    end
    @timers[id] = @clock.after(ms,&tick)
    id
  end
  def set_timeout(ms,&block) = schedule([ms.to_f,1].max,false,&block)
  def set_interval(ms,&block) = schedule([ms.to_f,1].max,true,&block)
  def clear_timeout(id) = @clock.queue.delete(@timers.delete(id))
  alias clear_interval clear_timeout
  alias cancel_animation_frame clear_timeout
  def request_animation_frame(&block) = set_timeout(1000.0/60) { block.call(@clock.now) }
  def close = @timers.keys.each { |id| clear_timeout(id) }
  def on_message(&block) = @receiver = block
  def receive(*data) = run { @receiver&.call(*data) }
end

class Subscriber
  attr_reader :device,:name
  def initialize(stream,device,name) = (@stream,@device,@name = stream,device,name)
  def send_data(value) = @stream.write(:down,{'message'=>value})
  def append(node,to: nil) = @stream.write(:down,{'append'=>node,'to'=>to})
  def error(text) = @stream.write(:down,{'error'=>text})
end

Performance = Data.define(:clock,:origin) do
  def now = clock.now-origin
end

class ServerScript
  include Scripts
  API = %i[storage on_open on_close broadcast broadcast_append performance].freeze
  attr_reader :storage,:performance
  def initialize(clock,storage)
    @clock,@storage,@clients,@timers = clock,storage,[],{}
    @performance = Performance.new(clock,clock.now)
    context(API)
  end
  def on_open(&block) = @opened = block
  def on_close(&block) = @closed = block
  def join(client,code)
    if @code && @code != code
      @clients.each { |c| run { @closed&.call(c) } }
      close
      @closed = @opened = @receiver = nil
      context(API)
    end
    @clients << client
    if @code != code
      @code = code
      run { @scope.eval(code,'server.rb',1) }
      @clients.each { |c| run { @opened&.call(c) } }
    else
      run { @opened&.call(client) }
    end
  end
  def leave(client)
    @clients.delete(client)
    run { @closed&.call(client) }
    close if @clients.empty?
  end
  def empty? = @clients.empty?
  def broadcast(value) = @clients.each { |c| c.send_data(value) }
  def broadcast_append(node,to: nil) = @clients.each { |c| c.append(node,to:) }
  def error(text) = @clients.each { |c| c.error(text) }
end

class Location
  def initialize(tab) = @tab = tab
  def href = @tab.state[:url]
  def search = @tab.query
  alias to_s href
  def assign(url) = @tab.navigate(url)
  alias href= assign
  def replace(url) = @tab.navigate(url,:replace)
  def reload = @tab.navigate(href,:reload)
end

class History
  def initialize(tab) = @tab = tab
  def back = go(-1)
  def forward = go(1)
  def go(delta) = @tab.go(delta)
  def length = @tab.urls.size
  def push_state(data,title,url) = @tab.remember(@tab.absolute(url),:push,data)
  def replace_state(data,title,url) = @tab.remember(@tab.absolute(url),:replace,data)
  def state = @tab.history_state
end

class Webring
  def initialize(tab) = @tab = tab
  def next = @tab.ride(1)
  def previous = @tab.ride(-1)
  def random = @tab.ride(:random)
end

class Window
  include Scripts
  attr_reader :programs
  Navigator = Data.define(:device,:name,:network)
  attr_reader :document,:location,:history,:local_storage,:observers,:events,:navigator,:performance
  def initialize(tab,clock,storage)
    @tab,@clock,@local_storage = tab,clock,storage
    @uid,@timers,@observers,@records = 0,{},{},{}
    @document = Node.new(self,'document')
    @events = Node.new(self,'window')
    @navigator = Navigator.new(tab.state[:device],*tab.names)
    @performance = Performance.new(clock,clock.now)
    @location,@history = Location.new(tab),History.new(tab)
    context(%i[window document location location= history local_storage console stream
               send_data fetch scroll_to audio_stop add_event_listener remove_event_listener
               alert confirm prompt navigator performance open log info warn error on_click on_click= dispatch_event discover webring])
    @programs = Programs.new(self)
    window.class.const_set(:Exe,@programs)
  end
  def next_id = @uid += 1
  def window = @scope.receiver
  def open(url) = @tab.open(url)
  def absolute(url) = @tab.absolute(url)
  def title = @tab.state[:title]
  def title=(text)
    @tab.title = text
  end
  def hidden? = @tab.hidden?
  def discover(&block) = @tab.discover { |places| run { block.call(places) } }
  def webring = Webring.new(@tab)
  def console = self
  def stream = self
  def emit(t,**fields) = @tab.emit(t,**fields)
  def location=(url)
    location.assign(url)
  end
  def send_data(data) = @tab.stream&.write(:up,data)
  def fetch(*) = raise('tylko streaming')
  def scroll_to(x,y) = emit('scroll',x:,y:)
  def audio_stop = emit('audio_stop')
  def add_event_listener(...) = events.add_event_listener(...)
  def remove_event_listener(...) = events.remove_event_listener(...)
  def on_click(...) = events.on_click(...)
  def on_click=(fn)
    events.on_click = fn
  end
  def dispatch_event(...) = events.dispatch_event(...)
  %w[log info warn error].each do |level|
    define_method(level) { |*args| emit('console',level:,text: args.join(' ')) }
  end
  %w[alert confirm prompt].each do |kind|
    define_method(kind) do |message,default = '',&block|
      @tab.ask(kind,message: message.to_s,default:) { |value| run { block&.call(value) } }
    end
  end

  attr_reader :pointer_lock_element
  def lock_pointer(target)
    return if target == @pointer_lock_element
    if target && (!@clicking || hidden? || !document.contains(target))
      return document.dispatch_event('pointerlockerror')
    end
    @pointer_lock_element = target
    emit('pointer_lock',node: target&.uid)
    document.dispatch_event('pointerlockchange')
  end
  def blur
    lock_pointer(nil)
    document.dispatch_event('blur')
  end
  def changed(node,type,key,fast: false)
    fast ? @tab.patch(node,key) : @tab.dirty
    lock_pointer(nil) if type == :child_list && @pointer_lock_element && !document.contains(@pointer_lock_element)
    observers.each do |observer,(target,subtree,opts)|
      next unless target == node || (subtree && target.contains(node))
      next unless opts.empty? || opts[type]
      (@records[observer] ||= []) << {target: node,type:,attribute_name: key}
    end
    return if @records.empty? || @queued
    @queued = set_timeout(1) do
      batch,@records,@queued = @records,{},nil
      batch.each { |obs,list| obs.notify(list) if observers.key?(obs) }
    end
  end

  def node(uid)
    return document unless uid
    document.descendants.find { |n| n.uid == uid } || raise('Nie ma węzła')
  end
  def append_part(data,depth)
    @parents ||= [document]
    node = Node.build(self,data)
    @parents.fetch(depth).append_child(node)
    @parents[depth+1] = node
  end
  def script(code) = run { @scope.eval(code,'strona.rb',1) }
  def loaded = run { document.dispatch_event('load') }
  def inline(code,event)
    old = @scope.local_variable_get(:event) if @scope.local_variable_defined?(:event)
    @scope.local_variable_set(:event,event)
    @scope.eval(code,'zdarzenie',1)
  ensure
    @scope.local_variable_set(:event,old)
  end
  def command(m)
    run do
      case m[:t]
      when 'eval'
        @scope.local_variable_set(:selected,node(m[:selected]))
        emit('console',level: 'input',text: m[:code])
        result = @scope.eval(m[:code],'konsola',1)
        emit('console',level: 'result',text: result.is_a?(Node) ? result.outer_yaml : result.inspect[0,4096])
      when 'set_yaml'
        node(m[:node]).outer_yaml = m[:yaml]
      when 'event'
        next blur if m[:type] == 'blur'
        target = node(m[:node])
        detail = m[:detail] || {}
        target.attributes['value'] = detail[:value] if detail.key?(:value)
        begin
          @clicking = m[:type] == 'click'
          target.dispatch_event(m[:type],detail)
        ensure
          @clicking = false
        end
      end
    end
  end
end
