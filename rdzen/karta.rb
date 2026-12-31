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
    @targets = []
    @last_dom = -100
    @patches = {}
    @source = @core.tab_address(device,id)
  end
  def net = @core.net
  def clock = @core.clock
  def emit(t,**fields) = @client.emit(t,tab: state[:id],**fields)
  def dirty = @dirty = true
  def patch(node,key)
    if hidden?
      dirty
    else
      (@patches[node] ||= {})[key] = true
    end
  end
  def dirty? = !hidden? && (@dirty || !@patches.empty?)
  def hidden? = @hidden
  def hidden=(value)
    return if @hidden == value
    @hidden = value
    view&.run do
      view.blur if value
      view.document.dispatch_event('visibilitychange')
    end
  end
  def names = [state[:device],network_of(state[:device])].map { |id| net.nodes[id][:name] }
  def ask(kind,**fields,&fn)
    gen = @generation
    @client.ask(state[:id],kind,fields) { |v| fn.call(v) if gen == @generation }
  end
  def status(stage,text)
    state.merge!(state: stage,status: text)
    @client.tabs
  end
  def fail_page(text)
    @waiting = @preview = nil
    status('error',text)
  end
  def dried = status('dried','Strumień wysechł')
  def close
    @generation += 1
    emit('pointer_lock',node: nil) if view&.pointer_lock_element
    stream&.close
    view&.close
    @view = @stream = @sources = nil
    @explorers = @places = @riding = nil
    @waiting = @preview = @page = @cached = @reveal = nil
    @dirty = false
    @patches.clear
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
      @targets.slice!(@index..)
    end
    urls[@index] = url
    @states[@index] = data unless mode == :reload
    @targets[@index] = nil unless mode == :reload
    state[:target] = @targets[@index]
    state.merge!(url:,back: @index > 0,forward: @index < urls.size-1)
    @client.tabs
  end
  def go(delta)
    return unless (@index+delta).between?(0,urls.size-1)
    @index += delta
    navigate(urls[@index],:reload)
  end

  def navigate(url,mode = :push,hard: false,target: nil)
    close
    @hard = hard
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
    @core.refresh if @core.catalog.refresh_files
    return search(url) unless url.start_with?('> ')
    @words = parts = url_parts(url)
    @numeric = parts.size == 1 && numeric?(parts.first)
    # Pełny URL jest do pokazania i zapisu, nie do ponownego pytania o nazwy.
    target ||= @targets[@index]
    if target
      page = @core.catalog.pages.find { |p| p.values_at(:origin,:word) == target }
      return connect(page,ask_server: page && page[:device] != state[:device])
    elsif @numeric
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
    connect(page,ask_server: true)
  end
  def later
    @attempt += 1
    return fail_page('Nie znaleziono nazwy') if @attempt > 12
    gen = @generation
    clock.after(100) { resolve if gen == @generation }
  end
  def connect(page,ask_server: false)
    return fail_page('Brak strony pod tym adresem') unless page
    state[:target] = @targets[@index] = page.values_at(:origin,:word)
    unless @numeric
      state[:url] = urls[@index] = full_url(page[:word],page[:device])
      state[:display] = short_url(page[:word],page[:device])
    end
    @origin = page[:origin]
    @page = page
    status('connecting','Otwieranie strumienia')
    @cache_key = JSON.generate([state[:device],@origin,page[:address],page[:word]])
    @cached = cache[@cache_key] unless @hard
    if @cached
      begin
        show_preamble(YAML.safe_load(@cached).fetch('preamble'),'cache','waiting')
      rescue StandardError
        cache.delete(@cache_key)
        @cached = nil
      end
    end
    @waiting = clock.now
    check_connection(@generation)
    if ask_server
      query_server(@generation)
    else
      @stream = Stream.new(self,@core,page,source)
    end
  end

  def query_server(gen)
    return unless gen == @generation && @waiting && !stream
    net.send_packet(state[:device],@page[:device],'PYTANIE',@page[:word]) do
      @stream = Stream.new(self,@core,@page,source) if gen == @generation && @waiting && !stream
    end
    clock.after(1500) { query_server(gen) }
  end

  def lost_target?
    @page && @core.catalog.pages.none? do |p|
      p.values_at(:origin,:address,:word) == @page.values_at(:origin,:address,:word)
    end
  end

  def check_connection(gen)
    clock.after(12_000) do
      next unless gen == @generation && @waiting
      if clock.now-@waiting >= 12_000
        stream&.close
        fail_page('Przerwano połączenie: brak odpowiedzi serwera')
      else
        check_connection(gen)
      end
    end
  end

  def cache = @core.store.data['preambles'] ||= {}

  def show_preamble(data,origin,comparison)
    preview = Preamble.new(data)
    @preview = preview.mode
    emit('preamble',origin:,comparison:,root: preview.root.wire,source: preview.style,token: @generation)
  end

  def server_preamble(data,raw)
    if @cached == raw
      emit('preamble',origin: 'cache',comparison: 'same')
    else
      result = @cached ? 'replaced' : @hard ? 'hard' : 'first'
      show_preamble(data,'server',result)
    end
    if state[:secure] == 'ok' && cache[@cache_key] != raw
      cache[@cache_key] = raw
      @core.persist
    end
  rescue Psych::Exception,KeyError,RuntimeError => e
    reject_preview(e.message)
  end

  def reject_preview(reason)
    Catalog.reject_preamble(@page,reason)
    cache.delete(@cache_key)
    @preview = nil
    emit('preamble',comparison: 'invalid')
    @core.refresh
  end

  def reveal
    @waiting = nil
    return unless @preview
    @preview = nil
    @reveal = true
    dirty
  end
  def certificate(cert)
    state.merge!(cert:,secure: cert[:valid] ? 'ok' : 'bad')
    cert[:valid] ? @client.tabs : fail_page('Nieprawidłowy podpis certyfikatu')
  end
  def receive(data,raw)
    @waiting = clock.now if @waiting
    size = raw.bytesize
    state[:docs] += 1
    state[:bytes] += size
    emit('doc',n: state[:docs],time: clock.now,bytes: size,head: raw[0,120])
    case data.keys.first
    when 'preamble'
      server_preamble(data['preamble'],raw) if state[:docs] == 1
    when 'meta'
      if state[:docs] == 1 && cache.delete(@cache_key)
        @core.persist
        @preview = nil
        emit('preamble',comparison: 'removed')
      end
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
    when 'program'
      view.programs.receive(data)
    when 'node'
      remember_node(data['node'],data['depth'])
      view.append_part(data['node'],data['depth'])
      tag = data['node']['tag']
      reveal if @preview != 'load' && %w[#text img canvas video input textarea progress hr].include?(tag)
    when 'script'
      if data['inline']
        remember_node({'tag'=>'script','text'=>data['script']},data['depth'])
      else
        @sources[:ruby] << data['script'] << "\n"
      end
      view.script(data['script'])
    when 'load'
      view.loaded
      reveal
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
    return unless dirty? && view
    if @dirty && now-@last_dom >= 1.0/15
      @dirty,@last_dom = false,now
      emit('dom',rev: @rev += 1,root: view.document.body&.wire || view.document.wire,reveal: !!@reveal)
    elsif !@patches.empty? && @rev > 0
      changes = @patches.filter_map do |node,keys|
        [node.uid,node.attributes.slice(*keys.keys)] if view.document.contains(node)
      end
      emit('patch',rev: @rev,changes:) unless changes.empty?
    else
      return
    end
    @patches.clear
  end
  def command(m)
    case m[:t]
    when 'suggest' then suggest(m[:query])
    when 'navigate' then navigate(m[:url])
    when 'restore' then navigate(m[:url],target: m[:target])
    when 'reload' then navigate(state[:url],:reload,hard: m[:hard] == true)
    when 'preamble_error'
      if @page && m[:token] == @generation
        if m[:origin] == 'server' || (@cached && @cached == cache[@cache_key] && state[:docs] > 0)
          reject_preview(m[:error])
        elsif state[:docs].zero?
          cache.delete(@cache_key)
          @cached = @preview = nil
        end
      end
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
