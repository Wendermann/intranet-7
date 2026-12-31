require_relative 'podstawy'

class Network
  attr_reader :nodes, :links, :clock, :arp, :learned, :routes, :pdus, :config
  attr_accessor :loss,:corrupt
  BROADCAST = '6-6-6-6-6'

  def initialize(config, clock, &report)
    @config, @clock, @report = config, clock, report || proc {}
    @nodes, @links, @arp, @learned, @pdus, @busy, @checked = {}, {}, {}, {}, {}, {}, {}
    @number = 0
    @in_flight = {}
    @macs = {}
    config[:devices].each do |d|
      Array(d[:ports]).each do |port|
        @macs[[d[:id],port[:name]]] = port[:mac] if /\A[0-6](?:-[0-6]){4}\z/.match?(port[:mac])
      end
    end
    @next_mac = @macs.values.map { |s| s.delete('-').to_i(7) }.max.to_i
    config[:devices].each { |d| add(d) }
    config[:links].each { |l| l.is_a?(Array) ? connect(*l) : connect(l[:a][0], l[:b][0], l) }
    rebuild
  end

  def snapshot = {devices: nodes.values, links: links.values}
  def fresh(prefix, table)
    i = 1
    i += 1 while table.key?(prefix+i.to_s)
    prefix+i.to_s
  end

  def add(d)
    kind = d.fetch(:kind)
    id = d[:id] || fresh(kind, nodes)
    router = kind == 'router'
    name = router ? "router##{id.delete('^0-9').to_i.to_s(7)}" : id
    nodes[id] = {id:, kind:, name:, x: 0, y: 0, on: true, root: false, parent: nil,
                 policy: router ? 'all' : 'ask', names: [], sites: [], static: [], ports: [],
                 address: nil, pending: 0}.merge(d)
  end

  def connect(a,b, opts = {})
    a,b = [a,b].map { |v| Array(v).first }
    raise 'Niepoprawne końce kabla' unless a != b && nodes[a] && nodes[b]
    id = opts[:id] || fresh('k', links)
    links[id] = {id:, a: port(a), b: port(b), delay: 8, up: true, blocked: false}.merge(opts)
  end
  def port(device)
    used = {}
    links.each_value do |link|
      link.values_at(:a,:b).each { |id,name| used[name] = true if id == device }
    end
    [device,fresh('p',used)]
  end

  def router?(id) = nodes[id][:kind] == 'router'
  def switch?(id) = nodes[id][:kind] == 'switch'
  def root(id)
    id = nodes[id][:parent] while nodes[id][:parent]
    id
  end

  def rebuild
    @epoch = @epoch.to_i + 1
    @checked.clear
    @busy.clear
    @arp.clear
    @learned.clear
    @edges = Hash.new { |h,k| h[k] = [] }
    nodes.each_value { |d| d[:ports] = []; d[:parent] = nil }
    links.each_value do |l|
      a,b = l[:a].first,l[:b].first
      l[:up] = nodes[a][:on] && nodes[b][:on]
      l[:blocked] = l[:up] && switch?(a) && switch?(b) && !!paths(a, :switch)[b]
      [l[:a],l[:b]].each do |id,name|
        address = @macs[[id,name]] ||= begin
          raise 'Wyczerpano adresy sprzętowe' if @next_mac >= 7**5-2
          (@next_mac += 1).to_s(7).rjust(5,'0').chars.join('-')
        end
        nodes[id][:ports] << {name:, mac: address, link: l[:id], up: l[:up]}
      end
      next unless usable?(l)
      @edges[a] << [b,l]
      @edges[b] << [a,l]
    end
    @lan = nodes.keys.to_h { |id| [id, paths(id, :lan).reject { |k,_| switch?(k) || k == id }] }
    roots = nodes.keys.select { |id| nodes[id][:root] && !nodes[id][:automatic] }
    # Samodzielna grupa nowych routerów dostaje tymczasowy korzeń do chwili
    # wpięcia jej do sieci z ustalonym adresem głównym.
    nodes.each_value { |d| d[:root] = false if d[:automatic] }
    nodes.each do |id,d|
      next unless router?(id) && d[:on]
      next unless (paths(id,:router).keys & roots).empty?
      next if d[:address]&.include?(':') && !d[:automatic]
      used = roots.map { |v| nodes[v][:address] }
      addr = (0...7**5).lazy.map { |i| i.to_s(7).rjust(5,'0').chars.join('.') }.find { |v| !used.include?(v) }
      raise 'Wyczerpano adresy główne' unless addr
      d.merge!(address: addr,root: true,automatic: true)
      roots << id
    end
    seen = roots.to_h { |id| [id,true] }
    queue = roots.dup
    until queue.empty?
      id = queue.shift
      children = @lan[id].keys.reject { |k| seen[k] }
      used = (nodes[id][:sites].flat_map { |s| Address.grants(s[:grant]) }.map { |g| g.delete_suffix(':0') })
      children.sort_by! { |k| nodes[k][:address].to_s.start_with?(nodes[id][:address]+':') ? 0 : 1 }
      children.each do |k|
        d = nodes[k]
        seen[k] = true
        d[:parent] = id
        prefix = nodes[id][:address]+':'
        suffix = d[:address].to_s.delete_prefix(prefix)
        unless d[:address].to_s.start_with?(prefix) && Address.free?(suffix, used)
          suffix = Address.allocate(used, d[:kind])
          d[:address] = prefix+suffix
        end
        used << suffix
        queue << k if router?(k)
      end
    end
    nodes.each_value { |d| d[:address] = nil unless seen[d[:id]] }
    @routes = {}
    roots.each do |id|
      paths_from_root = paths(id, :router)
      @routes[id] = roots.filter_map do |k|
        next if k == id || !paths_from_root[k]
        via = paths_from_root[k].map(&:first).find { |n| router?(n) }
        {prefix: nodes[k][:address], via:, kind: 'auto'}
      end
    end
    nodes.each_value do |d|
      d[:names].delete_if { |n| !visible(d[:id]).include?(n[:from]) || nodes[n[:from]].values_at(:name,:address) != n.values_at(:word,:address) }
      d[:names].each { |n| decide(d,n) if n[:state] == 'pending' }
      d[:pending] = d[:names].count { |n| n[:state] == 'pending' }
    end
  end

  def usable?(l) = l[:up] && !l[:blocked]
  def paths(start, mode)
    result = {start=>[]}
    todo = [start]
    until todo.empty?
      u = todo.shift
      @edges[u].each do |v,l|
        next if result.key?(v)
        next if mode == :switch && !switch?(v)
        next if mode == :router && !(switch?(v) || router?(v))
        result[v] = result[u]+[[v,l]]
        todo << v if switch?(v) || mode == :router
      end
    end
    result
  end

  def visible(id)
    d = nodes[id]
    return [] if !d[:on] || !d[:address]
    group = d[:parent] || id
    nodes.keys.select do |v|
      n = nodes[v]
      v != id && n[:on] && n[:address] &&
        (n[:parent] == group || v == group || n[:parent] == id ||
          (n[:root] && d[:root] && @routes[id].any? { |r| r[:via] && r[:prefix] == n[:address] }))
    end
  end

  def decide(d,n)
    choose(d,n,{'all'=>'accepted','none'=>'rejected'}.fetch(d[:policy],'pending'))
  end

  def choose(d,n,state)
    if state == 'accepted'
      d[:names].each do |old|
        old[:state] = 'rejected' if old[:word] == n[:word] && old[:state] == 'accepted'
      end
    end
    n[:state] = state
    d[:pending] = d[:names].count { |e| e[:state] == 'pending' }
  end

  def services(id)
    nodes[id][:sites].flat_map { |site| site[:pages] || [] }.filter_map do |page|
      page.slice(:word,:title,:description,:address,:ring) if page[:address]
    end
  end

  def advertise
    nodes.each do |id,d|
      visible(id).each do |v|
        src = nodes[v]
        payload = JSON.generate(word: src[:name],address: src[:address],services: services(v))
        send_packet(v,id,'NAZWA',payload) do |raw|
          next unless visible(id).include?(v)
          offer = JSON.parse(raw,symbolize_names: true)
          n = d[:names].find { |item| item[:from] == v }
          if n
            next if n[:services] == offer[:services]
            n[:services] = offer[:services]
          else
            n = offer.merge(from: v)
            d[:names] << n
            decide(d,n)
          end
          @report.call(:changed, id)
        end
      end
    end
  end

  def next_hop(a,b)
    return b if @lan[a].key?(b) && nodes[a][:static].empty?
    d = nodes[a]
    dest = nodes[b][:address]
    route = d[:static].select { |r| Address.under?(dest,r[:prefix]) }.max_by { |r| r[:prefix].size }
    return route[:via] if route
    return b if @lan[a].key?(b)
    return d[:parent] unless router?(a)
    child = @lan[a].keys.find { |k| nodes[k][:parent] == a && Address.under?(dest,nodes[k][:address]) }
    child || d[:parent] || @routes[a]&.find { |r| Address.under?(dest,r[:prefix]) }&.dig(:via)
  end

  def send_packet(a,b,kind,payload='', src: nil, dst: nil, **header, &done)
    return unless [a,b].all? { |v| nodes[v]&.dig(:on) && nodes[v][:address] }
    packet = {from: a, to: b, kind:, payload:, src: src || nodes[a][:address], dst: dst || nodes[b][:address],**header}
    return unless Address.valid?(packet[:dst]) && Address.valid?(packet[:src])
    epoch = @epoch
    if a == b
      return clock.after(1,true) do
        frame = distort(packet)
        done&.call(frame[:payload]) if epoch == @epoch && !invalid?(frame)
      end
    end
    forward(a,packet,[],&done)
  end

  def forward(a,p,visited,&done)
    return if visited.include?(a) || !nodes[a] || !nodes[p[:to]]
    return done&.call(p[:payload]) if a == p[:to]
    hop = next_hop(a,p[:to])
    path = @lan[a][hop]
    return unless path
    transmit = proc do
      wire(a,hop,path,p.merge(visited: visited+[a])) { |frame| forward(hop,frame,visited+[a],&done) }
    end
    if p[:kind] == 'NAZWA' || arp[[a,hop]]
      transmit.call
    else
      req = {kind: 'ARP', payload: nodes[hop][:address], from: a, to: hop,
             src: nodes[a][:address],dst: nodes[hop][:address],request: true}
      wire(a,hop,path,req) do
        reply = req.merge(from: hop,to: a,payload: mac(hop,a),request: false,src: req[:dst],dst: req[:src])
        wire(hop,a,@lan[hop][a],reply) do
          arp[[a,hop]] = mac(hop,a)
          arp[[hop,a]] = mac(a,hop)
          transmit.call
        end
      end
    end
  end

  def mac(a,b)
    link = @lan[a][b]&.first&.last
    nodes[a][:ports].find { |p| p[:link] == link&.dig(:id) }&.dig(:mac)
  end

  def distort(p)
    return p unless corrupt && p[:kind] == 'DANE'
    p.merge(payload: corrupt.call(p[:payload].dup))
  end

  def invalid?(p)
    return false unless p[:kind] == 'DANE'
    key = [p[:payload], p[:sha]]
    hit = @checked[key]
    return hit unless hit.nil?
    bad = begin
      Crypto.sha(Crypto.decrypt(p[:payload])) != p[:sha]
    rescue KeyError, RuntimeError
      true
    end
    @checked.shift if @checked.size >= 256
    @checked[key] = bad
  end

  CLIP = 900
  def self.clip_text(text, limit = CLIP)
    s = text.to_s
    return s if s.length <= limit
    "#{s[0, limit]}\n… pominięto #{s.length - limit}"
  end

  def self.clip_pdu(pdu)
    return pdu unless pdu
    clipped = pdu.dup
    clipped[:plain] = clip_text(pdu[:plain])
    clipped[:cipher] = clip_text(pdu[:cipher])
    clipped[:layers] = Array(pdu[:layers]).map do |layer|
      fields = Array(layer[:fields]).map { |k,v| [k, clip_text(v)] }
      layer.merge(fields:)
    end
    clipped
  end

  def wire(a,hop,path,p,source = a,&done)
    return unless path
    return done.call(p) if path.empty?
    b,l = path.first
    id = l[:id]
    t0 = [clock.now,@busy.fetch([id,a],0)].max
    @busy[[id,a]] = t0 + 1 + p[:payload].bytesize/4096.0
    t1 = @busy[[id,a]] + l[:delay]
    n = @number += 1
    epoch = @epoch
    sender = mac(source,hop)
    receiver = p[:request] || p[:kind] == 'NAZWA' ? BROADCAST : mac(hop,source)
    if clock.mode == 'sim'
      @in_flight[n] = describe(n,p,l,t0,t1,sender,receiver,"W drodze do #{b}")
    end
    @report.call(:flight, {id: n, link: id, from: a, to: b, t0:, t1:, kind: p[:kind]})
    clock.after(t1-clock.now,true) do
      @in_flight.delete(n)
      frame = distort(p)
      reason = if epoch != @epoch || !usable?(l)
                 'zmiana topologii'
               elsif loss&.call(p[:kind])
                 'utrata na kablu'
               elsif b == hop && invalid?(frame)
                 'niezgodna suma SHA-2 lub blok RSA-3'
               elsif b != hop && !switch?(b)
                 'inny odbiorca ramki'
               elsif b == hop && b != p[:to]
                 via = next_hop(b,p[:to])
                 if p[:visited].include?(via)
                   'pętla trasowania'
                 elsif !@lan[b][via]
                   'brak trasy'
                 end
               end
      if !reason && switch?(b)
        target = learned.dig(b,receiver)
        reason = 'port docelowy poza ścieżką' if target && target != path[1]&.last&.dig(:id)
      end
      if clock.mode == 'sim'
        action = if reason
                   "Odrzuci: #{reason}"
                 elsif switch?(b)
                   target ? "Przekaże przez #{target}" : "Rozgłosi przez #{(@edges[b].map { |_,c| c[:id] }-[id]).join(', ')}"
                 elsif via
                   "Przekaże do #{via} przez #{@lan[b][via].first.last[:id]}"
                 elsif p[:request]
                   'Odpowie adresem sprzętowym'
                 else
                   "Dostarczy do #{b}"
                 end
        record(n,b,frame,reason,l,t0,t1,sender,receiver,action)
      end
      next if reason
      if switch?(b)
        table = learned[b] ||= {}
        table[sender] = id
        unless target
          @edges[b].each do |other,cable|
            next if [id,path[1]&.last&.dig(:id)].include?(cable[:id])
            wire(b,hop,[[other,cable]],frame,source) {}
          end
        end
      end
      wire(b,hop,path.drop(1),frame,source,&done)
    end
  end

  def record(n,at,p,drop,link,t0,t1,sender,receiver,action)
    pdus[n] = describe(n,p,link,t0,t1,sender,receiver,action)
    pdus.shift if pdus.size > 1000
    @report.call(:event,{n:,time: clock.now,from: p[:from],at:,kind: p[:kind],info: pdus[n][:summary],result: drop ? 'drop' : 'ok'})
  end

  def pdu(n) = @in_flight[n] || pdus.fetch(n)

  def describe(n,p,link,t0,t1,sender,receiver,action)
    bytes = p[:payload]
    cipher = ''
    plain = bytes
    if p[:kind] == 'DANE'
      begin
        cipher = Crypto.digits(bytes)
        plain = Crypto.decrypt(bytes)
      rescue KeyError,RuntimeError
        plain = 'Niepoprawny blok'
      end
    end
    plain = plain.dup.force_encoding('UTF-8').scrub
    layers = []
    layer = lambda do |name,fields|
      layers << {name:,fields: fields.compact.map { |k,v| [k,v.to_s] }}
    end
    layer.call('Kabel','Łącze'=>link[:id],'Opóźnienie (ms)'=>link[:delay],'Start (ms)'=>t0.round(3),'Koniec (ms)'=>t1.round(3))
    layer.call('Ramka','Nadawca'=>sender,'Cel'=>receiver,'Typ'=>p[:kind],'SHA-2'=>p[:sha] || Crypto.sha(bytes))
    layer.call('Pakiet','Źródło'=>p[:src],'Cel'=>p[:dst],'Skoki'=>Array(p[:visited]).size)
    if p[:stream]
      layer.call('Strumień','Id'=>p[:stream],'Numer'=>p[:seq],'Potwierdzenie'=>p[:ack],'Okno'=>p[:window])
    end
    layer.call('RSA-3','n'=>6,'e'=>3,'Bloki'=>cipher) unless cipher.empty?
    label = {'ARP'=>p[:request] ? 'Kto ma adres?' : 'Adres sprzętowy','NAZWA'=>'Propozycja',
             'PYTANIE'=>'Szukane słowo','DANE'=>'Odszyfrowany fragment'}.fetch(p[:kind],'Dane')
    layer.call('Treść',label=>plain,'Decyzja'=>action)
    {n:,title: p[:kind],summary: "#{p[:src]} → #{p[:dst]} · #{action}",layers:,cipher:,plain:}
  end
end
