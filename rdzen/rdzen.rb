require_relative 'karta'

class Core
  attr_reader :net,:catalog,:clock,:clients,:store,:servers,:file
  def initialize(dir = ENV.fetch('INTRANET_DANE','dane'))
    @store = Store.new(dir)
    @clients,@counter = [],0
    @servers = {}
    config = store.read('siec') || YAML.safe_load_file('topologie/startowa.yaml')
    @file = config.fetch('file','startowa')
    load_config(config)
  end
  def next_id = @counter += 1
  def load_config(config)
    clients.each(&:close_tabs)
    @clock = Clock.new
    @net = Network.new(JSON.parse(JSON.generate(config),symbolize_names: true),clock) { |*args| report(*args) }
    @catalog = Catalog.new(net)
    periodic
  end
  def periodic
    clock.after(10_000) do
      net.advertise
      periodic
    end
  end
  def devices
    net.nodes.values.select { |d| %w[pc server].include?(d[:kind]) }.map { |d| d.slice(:id,:name,:address,:kind,:on) }
  end
  def occupied(d,skip = nil)
    used = d[:sites].reject { |s| s.equal?(skip) }.flat_map { |s| Address.grants(s[:grant]) }.map { |g| g.delete_suffix(':0') }
    net.nodes.each_value do |child|
      used << child[:address].delete_prefix(d[:address]+':') if child[:parent] == d[:id]
    end
    used
  end
  def tab_address(device,id)
    d = net.nodes[device]
    return unless d && d[:on] && d[:address]
    d[:browser] ||= Address.allocate(occupied(d))
    "#{d[:address]}:#{d[:browser]}:#{Address.leaf(id)}"
  end
  def report(type,event)
    if type == :changed
      clients.each(&:refresh_search)
      @changed = true
      return
    end
    clients.each do |c|
      next unless c.tracer?
      if type == :event
        c.emit('events',list: [event])
      elsif clock.mode == 'sim'
        c.emit('flights',list: [event])
      else
        c.emit('blink',links: [event[:link]])
      end
    end
  end
  def refresh
    @changed = false
    clients.each(&:refresh)
  end
  def tick(ms,now)
    clock.advance(ms*clock.speed) if clock.playing
    clients.each { |c| c.flush(now) }
    if !@last_clock || now-@last_clock >= 0.1
      refresh if @changed
      clients.each { |c| c.time if c.tracer? && clock.playing }
      @last_clock = now
    end
    if !@saved || now-@saved >= 2
      persist
      @saved = now
    end
  end
  def persist
    {'siec'=>net.snapshot.merge(file:),'stan'=>store.data}.each do |name,data|
      @cache ||= {}
      json = JSON.generate(data)
      next if json == @cache[name]
      store.write(name,data)
      @cache[name] = json
    end
  end
  def decision(d,n,value)
    raise 'Niepoprawna decyzja' unless %w[pending accepted rejected].include?(value)
    net.choose(d,n,value)
    clients.each(&:refresh_search)
    @changed = true
  end
  def topologies
    Dir.glob('topologie/*.yaml').map { |s| File.basename(s,'.yaml') } |
      Dir.glob(File.join(store.dir,'mapa-*.json')).map { |s| File.basename(s,'.json').delete_prefix('mapa-') }
  end
  def configure(d,m)
    if m[:address]
      a = m[:address]
      if a == 'auto'
        d[:root] = false
        d[:address] = nil
      else
        raise 'Niepoprawny adres' unless Address.valid?(a)
        if !a.include?(':')
          raise 'Tylko router może być siecią główną' unless d[:kind] == 'router'
          raise 'Adres zajęty' if net.nodes.values.any? { |v| v != d && v[:address] == a }
          d[:root] = true
          d[:automatic] = false
        else
          parent = net.nodes[d[:parent]] || raise('Brak routera')
          prefix = parent[:address]+':'
          suffix = a.delete_prefix(prefix)
          digits = suffix.split(':')
          reserved = d[:kind] == 'router' ? '2' : '1'
          raise 'Niepasujący adres' unless a.start_with?(prefix) && !digits.include?(reserved)
          raise 'Adres zarezerwowany na rozszerzenie' if digits.all? { |s| s == '6' }
          used = occupied(parent) - [d[:address].delete_prefix(prefix)]
          raise 'Adres zajęty' unless Address.free?(suffix,used)
        end
        d[:address] = a
      end
    end
    d.merge!(m.slice(:name,:policy))
  end
  def service(d,m)
    raise 'Przełącznik nie udostępnia stron' if d[:kind] == 'switch'
    site = d[:sites][m[:index]] if m[:index]
    raise 'Brak usługi' unless site || m[:t] == 'service_add'
    if m[:t] == 'service_remove'
      d[:sites].delete_at(m.fetch(:index))
      return
    end
    used = occupied(d,site)
    used << d[:browser] if d[:browser]
    if m[:t] == 'service_add'
      raise 'Nieznana usługa' unless catalog.dirs.include?(m[:dir])
      d[:sites] << {dir: m[:dir], grant: Address.allocate(used)+':0'}
    else
      Address.grants(m[:grant]).each do |g|
        path = g.delete_suffix(':0')
        raise 'Adres zarezerwowany na rozszerzenie' if path.split(':').all? { |s| s == '6' }
        raise 'Konflikt przydziału' unless Address.free?(path,used)
        used << path
      end
      site[:grant] = m[:grant]
    end
  end
  def edit(m)
    id = m[:id]
    d = net.nodes[id]
    case m[:t]
    when 'add' then net.add(m.slice(:kind,:x,:y))
    when 'move' then d.merge!(m.slice(:x,:y)); return refresh
    when 'remove'
      net.nodes.delete(id)
      net.links.delete_if { |_,l| [l[:a][0],l[:b][0]].include?(id) }
    when 'connect' then net.connect(m[:a],m[:b])
    when 'remove_link' then net.links.delete(id)
    when 'power' then d[:on] = m[:on]
    when 'link' then net.links.fetch(id)[:delay] = m[:delay].to_f.clamp(0,60_000)
    when 'configure' then configure(d,m)
    when 'name_decision'
      n = d[:names].find { |v| v[:word] == m[:word] && v[:address] == m[:address] }
      decision(d,n || raise('Nieznana propozycja'),m[:state])
      return refresh
    when 'service_add','service_remove','service_grant' then service(d,m)
    when 'route_add'
      raise 'Błędny prefiks' unless Address.valid?(m[:prefix])
      via = net.nodes.values.find { |v| [v[:id],v[:address]].include?(m[:via]) } || raise('Brak bramy')
      d[:static] << {prefix: m[:prefix],via: via[:id],kind: 'static'}
    when 'route_remove' then d[:static].delete_at(m[:index])
    when 'save'
      store.write('mapa-'+m[:name],net.snapshot)
      @file = m[:name]
      return refresh
    when 'load','reset'
      name = m[:t] == 'reset' ? 'startowa' : m[:name]
      raise 'Brak topologii' unless topologies.include?(name)
      config = store.read('mapa-'+name) unless m[:t] == 'reset'
      load_config(config || YAML.safe_load_file("topologie/#{name}.yaml"))
      @file = name
      clients.each(&:hello_again)
      return
    else raise 'Nieznane polecenie'
    end
    net.rebuild
    @catalog = Catalog.new(net)
    clients.each(&:check_tabs)
    refresh
  end
end

class Client
  attr_reader :core,:out
  def initialize(core)
    @core,@out,@tabs,@answers = core,''.b,{},{}
    core.clients << self
  end
  def emit(t,**fields)
    out << ("--- "+JSON.generate(fields.merge(t:))+"\n").b
  end
  def tracer? = @app == 'tracer'
  def net = core.net
  def clock = core.clock
  def data = core.store.data
  def tabs
    emit('tabs',tabs: @tabs.values.map(&:state),active: @active)
    show_active
  end
  def show_active = @tabs.each { |id,tab| tab.hidden = @hidden || id != @active }
  def library = emit('library',favorites: data['favorites'],history: data['history'])
  def visit(state)
    data['history'].unshift(state.slice(:title,:url).transform_keys(&:to_s).merge('time'=>Time.now.to_i))
    data['history'].pop while data['history'].size > 500
    library
  end
  def ask(tab,kind,fields,&fn)
    id = core.next_id
    @answers[id] = fn
    emit('ask',tab:,id:,kind:,**fields)
  end
  def new_tab(device,url = nil)
    id = @active = core.next_id
    device ||= core.devices.first&.dig(:id)
    tab = @tabs[id] = Tab.new(self,id,device)
    tabs
    tab.navigate(url) if url
  end
  def close_tabs
    @tabs.each_value(&:close)
    @tabs.clear
    @answers.clear
  end
  def check_tabs
    @tabs.each_value do |t|
      device = t.state[:device]
      if !net.nodes[device]
        if core.devices.empty?
          t.close
          t.fail_page('Brak komputerów')
        else
          t.switch(core.devices.first[:id])
        end
      elsif t.lost_target?
        t.close
        t.fail_page('Przerwano połączenie: strona jest niedostępna')
      elsif t.source != core.tab_address(device,t.state[:id])
        t.switch(device)
      end
    end
  end
  def flush(now) = @tabs.each_value { |t| t.flush(now) }
  def refresh_search
    @tabs.each_value do |tab|
      tab.publish_search
      tab.publish_places
    end
  end
  def dirty? = @tabs.values.any?(&:dirty?)
  def time
    emit('clock',now: clock.now,mode: clock.mode,playing: clock.playing,speed: clock.speed)
  end
  def detail
    d = net.nodes[@watch]
    return unless d
    tables = [{title: 'ARP',columns: %w[Adres MAC],rows: net.arp.filter_map { |(a,b),mac| [net.nodes[b][:address],mac] if a == @watch }},
              {title: 'Przełącznik',columns: %w[MAC Kabel],rows: net.learned.fetch(@watch,{}).to_a}]
    services = d[:sites].dup
    if d[:browser]
      services << {name: 'Przeglądarka',dir: '',grant: d[:browser]+':0',status: 'działa',pages: []}
    end
    emit('device',**d,fields: [['Nazwa',d[:name]],['Adres',d[:address].to_s]],services:,
         routes: d[:static]+Array(net.routes[@watch]),tables:)
  end
  def refresh
    if tracer?
      emit('topology',file: core.file,**net.snapshot)
      emit('files',topologies: core.topologies,sites: core.catalog.dirs)
      detail
    elsif @app == 'browser'
      current = core.devices
      emit('devices',devices: current) unless current == @devices
      @devices = current
      refresh_search
    end
  end
  def hello_again
    refresh
    if tracer?
      time
    else
      library
      new_tab(@device)
      emit('sim',playing: clock.playing)
    end
  end
  def handle(m)
    if !@app
      raise 'Oczekiwano hello' unless m[:t] == 'hello' && %w[browser tracer].include?(m[:app])
      @app,@device = m.values_at(:app,:device)
      hello_again
    elsif tracer?
      trace(m)
    else
      browse(m)
    end
  rescue StandardError => e
    emit('toast',level: 'error',text: "Błąd polecenia: #{e.message}")
  end
  def browse(m)
    id = m[:tab] || @active
    case m[:t]
    when 'new_tab' then new_tab(m[:device] || @tabs[@active]&.state&.dig(:device),m[:url])
    when 'close_tab'
      @tabs.delete(id)&.close
      @active = @tabs.keys.last if @active == id
      @tabs.empty? ? new_tab(nil) : tabs
    when 'activate' then @active = id if @tabs[id]; tabs
    when 'visibility'
      @hidden = m[:on] == false
      show_active
    when 'answer' then @answers.delete(m[:id])&.call(m[:value])
    when 'favorite'
      tab = @tabs[id]
      m[:url] = tab.absolute(m[:url]) if tab
      data['favorites'].delete_if { |f| f['url'] == m[:url] }
      data['favorites'] << m.slice(:title,:url).transform_keys(&:to_s) if m[:on]
      library
    when 'clear_history'
      data['history'].clear
      data.delete('preambles')
      core.persist
      library
    else @tabs.fetch(id).command(m)
    end
  end
  def trace(m)
    case m[:t]
    when 'set_mode'
      clock.mode = m[:mode] == 'sim' ? 'sim' : 'real'
      clock.playing = clock.mode == 'real'
      clock.speed = 1.0
    when 'play' then clock.playing = m[:on]
    when 'step' then clock.playing = false; clock.step
    when 'speed' then clock.speed = m[:value].to_f.clamp(0.01,100)
    when 'watch' then @watch = m[:id]; return detail
    when 'pdu' then return emit('pdu',**Network.clip_pdu(net.pdu(m[:n])))
    when 'clear_events' then net.pdus.clear; return emit('events_clear')
    when 'ping'
      a,b = m.values_at(:from,:to).map { |v| net.nodes.values.find { |d| [d[:id],d[:address]].include?(v) }&.dig(:id) }
      return net.send_packet(a,b,'ECHO') { net.send_packet(b,a,'ECHO') }
    else return core.edit(m)
    end
    core.clients.each { |c| c.tracer? ? c.time : c.emit('sim',playing: clock.playing) }
  end
end
