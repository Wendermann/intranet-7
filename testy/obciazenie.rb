class ObciazenieTest < Minitest::Test
  def setup
    @dir = Dir.mktmpdir('intranet-obc-')
    @sock_path = File.join(@dir,'rdzen.sock')
  end
  def teardown
    stop_daemon
    FileUtils.remove_entry(@dir) if @dir && File.directory?(@dir)
  end

  def stop_daemon
    return unless @daemon
    Process.kill('TERM',@daemon.pid) if @daemon.alive?
    @daemon.join(2)
    @daemon = nil
  end

  def start_daemon
    env = {'INTRANET_DANE'=>@dir,'INTRANET_SOCK'=>@sock_path}
    _,_,_,@daemon = Open3.popen3(env,RbConfig.ruby,'-r./rdzen/demon','-e','Daemon.new.run',
                                 chdir: File.expand_path('..',__dir__))
    Timeout.timeout(5) { sleep 0.02 until File.socket?(@sock_path) }
  end

  def send_msg(sock,**m) = sock.puts('--- '+JSON.generate(m))
  def drain(sock,buf)
    loop { buf << sock.read_nonblock(65536) }
  rescue IO::WaitReadable, EOFError
    buf
  end
  def take(buf)
    msgs = []
    while (i = buf.index("\n"))
      line = buf.slice!(0,i+1)
      msgs << JSON.parse(line.delete_prefix('--- '),symbolize_names: true) if line.start_with?('--- ')
    end
    msgs
  end
  def find_id(node,id)
    return node[:u] if node.is_a?(Hash) && node[:id] == id
    Array(node.is_a?(Hash) ? node[:c] : nil).each do |child|
      uid = find_id(child,id)
      return uid if uid
    end
    nil
  end

  def test_piec_kart_historia_przy_przeciaganiu
    log = (1..24).map { |i| {'seq'=>i,'who'=>'dom','text'=>"Kartka historyczna #{i} na sznurze."} }
    File.write(File.join(@dir,'stan.json'),JSON.generate(
      'history'=>[],'favorites'=>[],'local'=>{},
      'services'=>{'pc11/podworko'=>{'log'=>log,'seq'=>24,'greeted'=>{'pc11'=>true}}}
    ))
    start_daemon
    n = 5
    socks = n.times.map { UNIXSocket.new(@sock_path) }
    bufs = n.times.map { +'' }
    tabs = []
    yards = []
    hello = []
    socks.each { |s| send_msg(s,t: 'hello',app: 'browser',device: 'pc11') }
    Timeout.timeout(4) do
      loop do
        IO.select(socks,nil,nil,0.05)
        socks.each_with_index do |s,i|
          drain(s,bufs[i])
          take(bufs[i]).each { |m| tabs[i] = m[:active] if m[:t] == 'tabs' }
        end
        break if tabs.compact.size == n
      end
    end
    t0 = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    socks.each_with_index { |s,i| send_msg(s,t: 'navigate',tab: tabs[i],url: '> podwórko') }
    Timeout.timeout(2.5) do
      loop do
        IO.select(socks,nil,nil,0.01)
        socks.each_with_index do |s,i|
          drain(s,bufs[i])
          take(bufs[i]).each do |m|
            next unless m[:t] == 'dom'
            yards[i] ||= find_id(m[:root],'yard')
            hello[i] ||= true if m[:root].to_s.include?('Kartka historyczna 24')
          end
        end
        socks.each_with_index do |s,i|
          node = yards[i] || 1
          send_msg(s,t: 'event',tab: tabs[i],node:,type: 'pull',detail: {dx: 0,dy: 14})
        end
        break if hello.compact.size == n
      end
    end
    assert_equal n,hello.compact.size
    assert_operator Process.clock_gettime(Process::CLOCK_MONOTONIC)-t0,:<=,2.5
  ensure
    socks&.each { |s| s.close unless s.closed? }
  end

  def live_tick(core,last)
    now = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    core.tick((now-last)*1000,now)
    now
  end

  def test_exe_200kb_i_zwykla_strona
    core = Core.new(@dir)
    client = Client.new(core)
    client.handle(t: 'hello',app: 'browser',device: 'pc1')
    tab = client.instance_variable_get(:@tabs).values.first
    t0 = last = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    tab.navigate('> proba me izbi')
    load_at = nil
    loop do
      last = live_tick(core,last)
      chunk = client.out.slice!(0..)
      load_at ||= last-t0 if chunk.include?('load: true')
      break if load_at || last-t0 > 3
      sleep 0.005
    end
    refute_nil load_at
    assert_operator load_at,:>,0.35
    assert_operator load_at,:<,1.4

    blob = Random.new(2).bytes(200*1024)
    page = core.catalog.pages.find { |p| p[:word] == 'proba' }
    page[:programs] = page[:programs].merge('big.exe'=>blob)
    tab.navigate('> proba me izbi')
    t1 = last = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    docs = 0
    loop do
      last = live_tick(core,last)
      chunk = client.out.slice!(0..)
      docs += chunk.lines.count { |l| l.include?('program: big.exe') }
      files = tab.view&.programs&.instance_variable_get(:@files) || {}
      break if files['big.exe']&.bytesize == blob.bytesize
      break if last-t1 > 4
      sleep 0.005
    end
    files = tab.view&.programs&.instance_variable_get(:@files) || {}
    assert_equal blob.bytesize,files['big.exe']&.bytesize
    assert_operator Process.clock_gettime(Process::CLOCK_MONOTONIC)-t1,:<=,3.0
    seq = tab.stream.instance_variable_get(:@channels)[:down][:seq]
    assert_operator docs,:>,1
    assert_operator docs,:<=,20
    assert_operator seq,:<=,80
  end

  def test_zegar_aktualny_przed_zdarzeniem
    start_daemon
    sock = UNIXSocket.new(@sock_path)
    buf = +''
    send_msg(sock, t: 'hello', app: 'browser', device: 'pc1')
    tab = nil
    Timeout.timeout(4) do
      loop do
        IO.select([sock], nil, nil, 0.05)
        drain(sock, buf)
        take(buf).each { |m| tab = m[:active] if m[:t] == 'tabs' }
        break if tab
      end
    end
    send_msg(sock, t: 'navigate', tab:, url: '> proba me izbi')
    loaded = false
    Timeout.timeout(4) do
      loop do
        IO.select([sock], nil, nil, 0.05)
        drain(sock, buf)
        take(buf).each { |m| loaded ||= m[:t] == 'doc' && m[:head].to_s.include?('load: true') }
        break if loaded
      end
    end
    send_msg(sock, t: 'eval', tab:, code: 'console.log("ready")')
    Timeout.timeout(3) do
      loop do
        IO.select([sock], nil, nil, 0.05)
        drain(sock, buf)
        break if take(buf).any? { |m| m[:t] == 'console' && m[:text] == 'ready' }
      end
    end
    sleep 1.05
    send_msg(sock, t: 'eval', tab:, code: 'console.log("t=#{performance.now.round}")')
    line = nil
    Timeout.timeout(3) do
      loop do
        IO.select([sock], nil, nil, 0.05)
        drain(sock, buf)
        take(buf).each { |m| line = m[:text] if m[:t] == 'console' && m[:level] == 'log' && m[:text].to_s.start_with?('t=') }
        break if line
      end
    end
    assert_operator line.to_s[/\d+/].to_i, :>=, 900
  ensure
    sock&.close
  end

  def wait_msg(socks,bufs,timeout)
    Timeout.timeout(timeout) do
      catch(:done) do
        loop do
          IO.select(socks,nil,nil,0.05)
          socks.each_with_index do |s,i|
            drain(s,bufs[i])
            take(bufs[i]).each { |m| yield m,i }
          end
        end
      end
    end
  end

  def finish_wait = throw(:done)

  def with_tracer
    sock = UNIXSocket.new(@sock_path)
    buf = +''
    send_msg(sock,t: 'hello',app: 'tracer')
    ready = false
    wait_msg([sock],[buf],4) do |m,_|
      ready ||= m[:t] == 'clock'
      finish_wait if ready
    end
    yield sock,buf
  ensure
    sock&.close
  end

  def set_speed(sock,buf,value)
    send_msg(sock,t: 'speed',value:)
    seen = false
    wait_msg([sock],[buf],4) do |m,_|
      seen ||= m[:t] == 'clock' && m[:speed].to_f == value.to_f
      finish_wait if seen
    end
  end

  def open_tabs(n,url,drain_socks = [],drain_bufs = [])
    socks = n.times.map { UNIXSocket.new(@sock_path) }
    bufs = n.times.map { +'' }
    tabs = []
    socks.each { |s| send_msg(s,t: 'hello',app: 'browser',device: 'pc1') }
    wait_msg(socks+drain_socks,bufs+drain_bufs,4) do |m,i|
      tabs[i] = m[:active] if i < n && m[:t] == 'tabs'
      finish_wait if tabs.compact.size == n
    end
    socks.each_with_index { |s,i| send_msg(s,t: 'navigate',tab: tabs[i],url:) }
    ready = []
    wait_msg(socks+drain_socks,bufs+drain_bufs,6) do |m,i|
      ready[i] ||= true if i < n && m[:t] == 'doc' && m[:head].to_s.include?('load: true')
      finish_wait if ready.compact.size == n
    end
    [socks,bufs,tabs]
  end

  def test_zalew_send_data_nie_blokuje_drugiej_karty
    start_daemon
    floods = {
      'male' => "loop { send_data('x') }",
      'duze' => "loop { send_data('x'*100_000) }",
      'tablica' => "loop { send_data([{'blob'=>'p'*90_000}, ['q'*90_000, 'r'*90_000]]) }",
      'liczby' => "z=Array.new(20000){|i| i}; loop { send_data(z) }",
      'cykl' => "z=[]; z<<z; send_data(z)",
      'interval' => "@flood = set_interval(1) { 100.times { send_data('x') } }"
    }
    with_tracer do |tracer,tbuf|
      floods.each do |name,code|
        set_speed(tracer,tbuf,100)
        socks,bufs,tabs = open_tabs(2,'> proba me izbi',[tracer],[tbuf])
        begin
          set_speed(tracer,tbuf,1)
          settled = []
          socks.each_with_index { |s,i| send_msg(s,t: 'eval',tab: tabs[i],code: "console.log('gotowe')") }
          wait_msg(socks+[tracer],bufs+[tbuf],4) do |m,i|
            settled[i] ||= true if i < 2 && m[:t] == 'console' && m[:text] == 'gotowe'
            finish_wait if settled.compact.size == 2
          end
          send_msg(socks[0],t: 'eval',tab: tabs[0],code:)
          t0 = Process.clock_gettime(Process::CLOCK_MONOTONIC)
          mark = "druga-#{name}"
          send_msg(socks[1],t: 'eval',tab: tabs[1],code: "console.log('#{mark}')")
          saw = false
          err = nil
          wait_msg(socks+[tracer],bufs+[tbuf],4) do |m,i|
            saw ||= i == 1 && m[:t] == 'console' && m[:text] == mark
            err ||= m[:text] if i == 0 && m[:t] == 'console' && m[:level] == 'error'
            finish_wait if saw
          end
          dt = Process.clock_gettime(Process::CLOCK_MONOTONIC)-t0
          assert saw, name
          assert_operator dt,:<,0.7, name
          wait_msg(socks+[tracer],bufs+[tbuf],8) do |m,i|
            err ||= m[:text] if i == 0 && m[:t] == 'console' && m[:level] == 'error'
            finish_wait if err
          end unless err
          assert err, name
          send_msg(socks[0],t: 'eval',tab: tabs[0],code: 'clear_interval(@flood) if @flood')
          echo = false
          set_speed(tracer,tbuf,100)
          deadline = Process.clock_gettime(Process::CLOCK_MONOTONIC)+25
          loop do
            remain = deadline-Process.clock_gettime(Process::CLOCK_MONOTONIC)
            break if remain <= 0
            send_msg(socks[0],t: 'eval',tab: tabs[0],code: "send_data('stuk')")
            failed = false
            begin
              wait_msg(socks+[tracer],bufs+[tbuf],remain) do |m,i|
                echo ||= i == 0 && m.to_s.include?('Echo:')
                failed ||= i == 0 && m[:t] == 'console' && m[:level] == 'error'
                finish_wait if echo || failed
              end
            rescue Timeout::Error
            end
            break if echo
          end
          assert echo, name
        ensure
          socks&.each { |s| s.close unless s.closed? }
        end
      end
    ensure
      set_speed(tracer,tbuf,1) rescue nil
    end
  end
end
