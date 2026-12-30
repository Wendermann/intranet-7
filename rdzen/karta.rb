require_relative 'strumien'
require_relative 'szukanie'

class Tab
  include Directory
  attr_reader :state,:urls,:stream,:view,:source,:query
  NEWLINES = ["\r","\n","\v","\f","\u0085","\u2028","\u2029"].freeze
  def title=(text)
    state[:title] = text.to_s
    @client.tabs
  end
  def open(url) = @client.new_tab(state[:device],url)
  def initialize(client,id,device)
    @client,@core = client,client.core
    @state = {id:,device:,title: 'Nowa karta',url: '',state: 'start',status: 'Gotowe',
              secure: 'none',cert: nil,back: false,forward: false,bytes: 0,docs: 0}
    @urls,@states,@index,@rev,@generation = [''],[nil],0,0,0
    @last_dom = -100
    @source = @core.tab_address(device,id)
  end
  def net = @core.net
  def clock = @core.clock
  def emit(t,**fields) = @client.emit(t,tab: state[:id],**fields)
  def dirty = @dirty = true
  def dirty? = @dirty
  def ask(kind,**fields,&fn)
    gen = @generation
    @client.ask(state[:id],kind,fields) { |v| fn.call(v) if gen == @generation }
  end
  def status(stage,text)
    state.merge!(state: stage,status: text)
    @client.tabs
  end
  def fail_page(text) = status('error',text)
  def dried = status('dried','Strumień wysechł')
  def close
    @generation += 1
    stream&.close
    view&.close
    @view = @stream = @sources = nil
    @dirty = false
    emit('audio_stop')
  end
  def switch(device)
    raise 'Brak komputera' unless @core.devices.any? { |d| d[:id] == device }
    close
    state[:device] = device
    @source = @core.tab_address(device,state[:id])
    navigate(state[:url],:reload)
  end
  def history_state = @states[@index]
  def remember(url,mode,data = nil)
    if mode == :push
      @index += 1
      urls.slice!(@index..)
      @states.slice!(@index..)
    end
    urls[@index] = url
    @states[@index] = data unless mode == :reload
    state.merge!(url:,back: @index > 0,forward: @index < urls.size-1)
    @client.tabs
  end
  def go(delta)
    return unless (@index+delta).between?(0,urls.size-1)
    @index += delta
    navigate(urls[@index],:reload)
  end

  def navigate(url,mode = :push)
    close
    raise 'Niepoprawny URL' unless url.is_a?(String)
    url = url.dup.force_encoding('UTF-8')
    return fail_page('Niepoprawny URL') unless url.valid_encoding? && NEWLINES.none? { |c| url.include?(c) }
    @query = ''
    state.merge!(secure: 'none',cert: nil,docs: 0,bytes: 0,title: url,display: url)
    remember(url,mode)
    return status('start','Gotowe') if url.empty? && mode == :reload
    @source = @core.tab_address(state[:device], state[:id])
    return fail_page('Urządzenie nie jest podłączone') unless source
    status('resolving','Rozpoznawanie nazwy')
    return search(url) unless url.start_with?('> ')
    @words = parts = url_parts(url)
    @numeric = parts.size == 1 && numeric?(parts.first)
    if @numeric
      connect(@core.catalog.pages.find { |page| page[:address] == parts.first })
    elsif parts.size == 1 || absolute(url) == full_url(parts.first,state[:device])
      connect(@core.catalog.pages.find { |page| page[:device] == state[:device] && page[:word] == parts.first })
    else
      @attempt = 0
      resolve
    end
  end

  def resolve
    device = state[:device]
    short = @words.size == 2
    owner = short ? network_of(device) : net.root(device)
    @words.drop(1).reverse_each.with_index do |word,i|
      network = i.zero? && !short
      who = net.nodes[short ? device : owner]
      matches = lambda do |n|
        peer = net.nodes[n[:from]]
        n[:word] == word && (network ? peer[:kind] == 'router' : network_of(n[:from]) == owner)
      end
      candidates = who[:names].select(&matches)
      if who[:name] == word && (network || (!short && who[:root]))
        candidates << {from: owner,state: 'accepted'}
      end
      if network && candidates.empty?
        # Zagnieżdżone routery ogłaszają się rodzicom, nie poza podsieć.
        net.nodes.each_value do |router|
          next unless router[:kind] == 'router'
          child = router[:names].find { |n| matches.call(n) && net.nodes[n[:from]][:parent] == router[:id] }
          next unless child
          who,candidates = router,[child]
          break
        end
      end
      local = net.nodes[device][:names].select(&matches)
      if !local.empty?
        who,candidates = net.nodes[device],local
      elsif candidates.any? { |n| net.visible(device).include?(n[:from]) }
        return later
      end
      entry = candidates.min_by { |n| %w[accepted pending rejected].index(n[:state]) }
      return later unless entry
      return fail_page('Nazwa odrzucona') if entry[:state] == 'rejected'
      if entry[:state] == 'pending'
        current = who[:names].find { |n| n[:word] == word && n[:state] == 'accepted' }
        from = net.nodes[entry[:from]][:name]
        return ask('name',word:,address: entry[:address],from:,current: current&.dig(:address)) do |v|
          @core.decision(who,entry,v == true || v == 'accepted' ? 'accepted' : 'rejected')
          resolve
        end
      end
      owner = entry[:from]
    end
    page = @core.catalog.pages.find { |p| p[:device] == owner && p[:word] == @words.first }
    return fail_page('Brak strony') unless page
    gen = @generation
    net.send_packet(device,owner,'PYTANIE',@words.first) { connect(page) if gen == @generation && !stream }
    clock.after(1500) { later if gen == @generation && !stream }
  end
  def later
    @attempt += 1
    return fail_page('Nie znaleziono nazwy') if @attempt > 12
    gen = @generation
    clock.after(100) { resolve if gen == @generation }
  end
  def connect(page)
    return fail_page('Brak strony pod tym adresem') unless page
    unless @numeric
      state[:url] = urls[@index] = full_url(page[:word],page[:device])
      state[:display] = short_url(page[:word],page[:device])
    end
    @origin = page[:origin]
    status('connecting','Otwieranie strumienia')
    @stream = Stream.new(self,@core,page,source)
  end
  def certificate(cert)
    state.merge!(cert:,secure: cert[:valid] ? 'ok' : 'bad')
    cert[:valid] ? @client.tabs : fail_page('Nieprawidłowy podpis certyfikatu')
  end
  def receive(data,raw)
    size = raw.bytesize
    state[:docs] += 1
    state[:bytes] += size
    emit('doc',n: state[:docs],time: clock.now,bytes: size,head: raw[0,120])
    case data.keys.first
    when 'meta'
      @sources = {yaml: '',ruby: +'',rust: ''}
      @source_nodes = []
      state[:title] = data['meta']
      storage = @core.store.data['local'][state[:device]+'/'+@origin] ||= {}
      @view = Window.new(self,clock,storage)
      status('streaming','Strumień otwarty')
      @client.visit(state)
    when 'style'
      @sources[:rust] = data['style']
      emit('style',source: data['style'])
    when 'node'
      remember_node(data['node'],data['depth'])
      view.append_part(data['node'],data['depth'])
    when 'script'
      if data['inline']
        remember_node({'tag'=>'script','text'=>data['script']},data['depth'])
      else
        @sources[:ruby] << data['script'] << "\n"
      end
      view.script(data['script'])
    when 'load' then view.loaded
    when 'append'
      doc = view.document
      parent = data['to'] ? doc.get_element_by_id(data['to']) : doc.body
      parent ? parent.append(data['append']) : view.error('Brak celu append')
    when 'error' then view.error(data['error'])
    when 'message' then view.receive(data['message'])
    end
    @client.tabs
  rescue StandardError => e
    fail_page("Błąd strony: #{e.message}")
  end
  def remember_node(node,depth)
    copy = node.dup
    (@source_nodes[depth-1]['children'] ||= []) << copy if depth > 0
    @source_nodes[depth] = copy
  end
  def flush(now)
    return unless @dirty && view && now-@last_dom >= 1.0/15
    @dirty,@last_dom = false,now
    emit('dom',rev: @rev += 1,root: view.document.body&.wire || view.document.wire)
  end
  def command(m)
    case m[:t]
    when 'suggest' then suggest(m[:query])
    when 'navigate' then navigate(m[:url])
    when 'reload' then navigate(state[:url],:reload)
    when 'back' then go(-1)
    when 'forward' then go(1)
    when 'set_device' then switch(m[:device])
    when 'continue_insecure' then stream&.start if state[:secure] == 'bad'
    when 'stop'
      close
      status('dried','Zatrzymano')
    when 'get_sources'
      @sources[:yaml] = YAML.dump(@source_nodes.first) if @sources && @source_nodes.first
      emit('sources',**(@sources || {yaml: '',ruby: '',rust: ''}))
    when 'style_report' then m[:errors].each { |e| view&.error(e) }
    else view&.command(m)
    end
  end
end
