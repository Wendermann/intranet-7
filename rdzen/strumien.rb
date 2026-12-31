require_relative 'okno'
require_relative 'siec'
require_relative 'preambula'

class Catalog
  attr_reader :pages, :dirs
  def initialize(net)
    @net = net
    @root = File.expand_path('strony')
    load_sites
  end

  def stamp(path)
    stat = File.stat(path)
    [stat.ino,stat.size,stat.mtime,stat.ctime]
  rescue SystemCallError
    nil
  end

  def refresh_files
    return false unless @files.any? { |path,old| stamp(path) != old }
    load_sites
    true
  end

  def load_sites
    @files = {@root=>stamp(@root)}
    @pages = []
    @dirs = Dir.glob('*/site.yaml',base: @root).map { |file| File.dirname(file) }
    @net.nodes.each_value do |d|
      d[:sites].each do |site|
        site[:pages] = []
        next unless dirs.include?(site[:dir])
        base = File.realpath(File.join(@root,site[:dir]))
        @files[base] = stamp(base)
        read = lambda do |name,binary: false|
          file = File.join(base,name)
          @files[file] = stamp(file)
          path = File.realpath(file)
          raise 'Plik poza usługą' unless path.start_with?(base+'/')
          if binary
            raise 'Za duży EXE' if File.size(path) > PE::MAX
            File.binread(path)
          else
            File.read(path,encoding: 'UTF-8')
          end
        end
        spec = YAML.safe_load(read.call('site.yaml'))
        site[:name] = spec['name'] || site[:dir]
        site[:status] = d[:address] ? 'działa' : 'brak adresu'
        spec.fetch('pages').each_with_index do |item,i|
          word = item.fetch('word')
          title = item.fetch('title',word)
          description = item.fetch('description',spec.fetch('description',''))
          suffix = Address.page(site[:grant],i)
          address = "#{d[:address]}:#{suffix}" if suffix && d[:address]
          status = address ? 'działa' : 'brak przydziału'
          ring = item['ring'] == true
          site[:pages] << {word:,title:,description:,address:,status:,ring:}
          next unless address
          sources = {yaml: read.call(item.fetch('file'))}
          scripts = Array(item['scripts']).map { |name| read.call(name) }
          programs = Array(item['programs']).to_h { |name| [name,read.call(name,binary: true)] }
          sources[:ruby] = scripts.join("\n")
          sources[:rust] = Array(item['styles']).map { |name| read.call(name) }.join("\n")
          server = File.file?(base+'/server.rb') ? read.call('server.rb') : ''
          page = {word:,title:,description:,address:,sources:,server:,device: d[:id],origin: "#{d[:id]}/#{site[:dir]}",
                  scripts:,programs:,bad: spec['bad_signature'] == true,site:}
          pages << page
          if item.keys.any? { |k| k.to_s.start_with?('preamble') }
            page[:preamble] = -> { Preamble.load(item,read) }
            self.class.preamble(page)
          end
        end
      rescue StandardError => e
        site[:status] = "Błąd usługi: #{e.class}"
      end
    end
    @net.advertise
  end

  # Walidacja przy wczytaniu usługi daje od razu diagnostykę w tracerze.
  # Przy SUB czytamy ponownie, żeby zmiana plików nie wymagała restartu.
  def self.preamble(page)
    page[:preamble]&.call
  rescue StandardError => e
    reject_preamble(page,e.message)
    nil
  end

  def self.reject_preamble(page,reason)
    page[:preamble] = nil
    message = "Preambuła „#{page[:word]}”: #{reason}. Strona działa bez niej."
    site = page[:site]
    site[:status] = message
    site[:pages].find { |p| p[:address] == page[:address] }[:status] = message
  end
end

class Stream
  WINDOW = 4
  RETRY = 450
  # Na żywo serwer rozkłada treść strony na około 0,7 s, żeby było widać, jak dopływa.
  LOAD = 700.0
  BULK = 2400.0
  CHUNK = 16384
  PART = 16384
  WAITING = 1024
  def initialize(tab,core,page,source)
    @tab,@core,@page,@source = tab,core,page,source
    @id = core.next_id
    @clock,@net = core.clock,core.net
    @channels = {}
    [:up,:down].each do |dir|
      @channels[dir] = {seq: 0,next: 1,pending: [],sent: {},received: {},buffer: ''.b}
    end
    @last = @clock.now
    subscribe
  end

  def packet(dir,kind,body = '',**header,&block)
    a,b = @tab.state[:device],@page[:device]
    src,dst = @source,@page[:address]
    a,b,src,dst = b,a,dst,src if dir == :down
    @net.send_packet(a,b,kind,body,src:,dst:,stream: @id,window: WINDOW,**header) do |bytes|
      block&.call(bytes) unless @closed
    end
  end

  def subscribe
    return if @closed || @cert
    packet(:up,'SUB',@page[:address]) do |subject|
      cert = Crypto.cert(subject)
      cert[:signature] ^= 1 if @page[:bad]
      packet(:down,'CERT',JSON.generate(cert)) do |data|
        next if @cert
        @cert = JSON.parse(data,symbolize_names: true)
        @cert[:valid] = Crypto.valid?(@cert,@page[:address])
        @tab.certificate(@cert)
        start if @cert[:valid]
      end
    end
    @clock.after(RETRY) { subscribe }
  end

  def start
    return unless @cert && !@started && !@closed
    @started = @loading = true
    sources = @page[:sources]
    if @page[:preamble]
      intro = Catalog.preamble(@page)
      intro ? write(:down,{'preamble'=>intro}) : @core.refresh
    end
    write(:down,{'meta'=>@page[:title]})
    write(:down,{'style'=>sources[:rust]})
    @page.fetch(:programs,{}).each do |name,bytes|
      0.step([bytes.size-1,0].max,CHUNK) do |offset|
        chunk = bytes.byteslice(offset,CHUNK)
        write(:down,{'program'=>name,'offset'=>offset,'last'=>offset+chunk.size == bytes.size,
                     'base64'=>[chunk].pack('m0')})
      end
    end
    parts = yaml_docs(sources[:yaml])
    if parts.first.is_a?(Hash) && parts.first['tag'] == 'body'
      send_node(parts.shift,0)
    else
      send_node({'tag'=>'body'},0)
    end
    parts.each { |node| send_node(node,1) }
    @page[:scripts].each { |code| write(:down,{'script'=>code}) }
    write(:down,{'load'=>true})
    @last_part = @channels[:down][:seq]
    bytes = @page.fetch(:programs,{}).sum { |_,data| data.bytesize }
    bytes += sources[:yaml].bytesize + sources[:rust].bytesize + @page[:scripts].sum(&:bytesize)
    span = bytes <= 16_384 ? LOAD : [LOAD+(bytes-16_384)*(BULK-LOAD)/(200*1024), BULK].min
    @pace = (span/[@last_part,1].max).clamp(0.4, bytes <= 16_384 ? 40 : 18)
    @loading = false
    pump(:down)
    @key = @page[:origin]
    storage = @core.store.data['services'][@key] ||= {}
    @server = @core.servers[@key] ||= ServerScript.new(@clock,storage)
    device = @tab.state[:device]
    @client = Subscriber.new(self,device,@tab.net.nodes[device][:name])
    @server.join(@client,@page[:server])
    heartbeat
  rescue Psych::Exception,KeyError => e
    close
    @tab.fail_page("Błąd źródła strony: #{e.message}")
  end

  def send_node(node,depth)
    node = {'tag'=>'#text','text'=>node.to_s} unless node.is_a?(Hash)
    if node['tag'] == 'script'
      write(:down,{'script'=>node.fetch('text',''),'inline'=>true,'depth'=>depth})
      return
    end
    children = Array(node['children'])
    if node['tag'] != '#text' && node.key?('text')
      children = [node['text']]+children
      node = node.except('text')
    end
    write(:down,{'node'=>node.except('children'),'depth'=>depth})
    children.each { |child| send_node(child,depth+1) }
  end

  def heartbeat
    @clock.after(2000) do
      next if @closed
      packet(:down,'TETNO') { alive }
      @tab.dried if @clock.now-@last > 8000 && @tab.state[:state] == 'streaming'
      heartbeat
    end
  end

  def alive
    @last = @clock.now
    @tab.status('streaming','Wznowiono strumień') if @tab.state[:state] == 'dried'
  end

  def close
    return if @closed
    packet(:up,'STOP')
    @closed = true
    if @server
      @server.leave(@client)
      @core.servers.delete(@key) if @server.empty?
    end
  end

  def yaml_value(value)
    case value
    when Array then value.map { |v| yaml_value(v) }
    when Hash then value.transform_keys(&:to_s).transform_values { |v| yaml_value(v) }
    when Symbol then value.to_s
    else value
    end
  end

  def waiting(dir)
    @channels[dir][:pending].size
  end

  def write(dir,value)
    return if @closed
    return if Scripts.defer_write(self,dir,value)
    write_now(dir,value)
  end

  def write_now(dir,value)
    return if @closed
    ch = @channels[dir]
    data = YAML.safe_dump(yaml_value(value)).b
    data << "...\n" unless data.end_with?("\n...\n")
    parts = []
    0.step(data.bytesize-1,PART) do |i|
      part = data.byteslice(i,PART)
      parts << [Crypto.encrypt(part),Crypto.sha(part)]
    end
    Thread.handle_interrupt(Timeout::Error => :never) do
      parts.each do |bits|
        seq = ch[:seq] += 1
        ch[:pending] << [seq,bits]
      end
    end
    pump(dir)
  end

  def pump(dir)
    return if @loading && dir == :down
    ch = @channels[dir]
    until ch[:pending].empty?
      break if !ch[:sent].empty? && ch[:pending].first.first >= ch[:sent].keys.min + WINDOW
      break if dir == :down && early?(ch[:pending].first.first)
      n,bits = ch[:pending].shift
      ch[:sent][n] = bits
      transmit(dir,n)
    end
  end

  def early?(n)
    return false if @clock.mode == 'sim' || n > @last_part
    wait = @next_part.to_f-@clock.now
    if wait <= 0
      @next_part = @clock.now+@pace
      return false
    end
    @waiting ||= @clock.after(wait) do
      @waiting = nil
      pump(:down) unless @closed
    end
  end

  def transmit(dir,n,wait = RETRY)
    ch = @channels[dir]
    return if @closed || !ch[:sent][n]
    bytes,sha = ch[:sent][n]
    packet(dir,'DANE',bytes,seq: n,sha:) do |bits|
      alive
      seq,chunk = n,Crypto.decrypt(bits)
      packet(dir == :up ? :down : :up,'ACK',seq.to_s,ack: seq) do |ack|
        ch[:sent].delete(ack.to_i)
        pump(dir)
      end
      next if seq < ch[:next]
      ch[:received][seq] = chunk
      while !@closed && (part = ch[:received].delete(ch[:next]))
        ch[:next] += 1
        ch[:buffer] << part
        next unless ch[:buffer].end_with?("\n...\n")
        raw,ch[:buffer] = ch[:buffer].force_encoding('UTF-8'),''.b
        deliver(dir,raw)
      end
    end
    @clock.after(wait) { transmit(dir,n,[wait*2,8000].min) }
  end

  def deliver(dir,raw)
    value = YAML.safe_load(raw)
    dir == :up ? @server.receive(@client,value) : @tab.receive(value,raw)
  rescue Psych::Exception,ArgumentError
    @tab.fail_page('Uszkodzony dokument YAML')
  end
end
