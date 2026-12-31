class SymulacjaTest
  def second_tab
    @client.handle(t: 'new_tab',url: URL)
    @clock.advance(1300)
    @client.instance_variable_get(:@tabs).values.last
  end

  def test_dokumenty_w_czasie
    @core.edit(t: 'link',id: 'k12',delay: 100)
    page[:programs] = {}
    page[:sources][:yaml] = <<~YAML
      ---
      tag: body
      children:
        - {tag: h1, text: Początek}
        - tag: script
          text: |
            seen = document.body.text_content
            document.add_event_listener('load') { document.title = seen + '/' + document.body.text_content }
        - {tag: p, text: Koniec}
    YAML
    page[:scripts] = ["seen += ':' + document.query_selector('p').text_content", "seen += '!'"]
    @tab.navigate(URL)
    150.times { |i| @core.tick(20,i*0.02) }
    output = messages
    versions = output.select { |m| m[:t] == 'dom' }.map { |m| m[:root].to_s }
    assert_operator versions.size,:>,1
    assert versions.any? { |s| s.include?('Początek') && !s.include?('Koniec') }
    assert_includes versions.last,'Koniec'
    assert_equal 'Początek:Koniec!/PoczątekKoniec',@tab.state[:title]
    docs = output.select { |m| m[:t] == 'doc' }.map { |m| m[:head].lines[1].split(':').first }
    assert_equal %w[preamble meta style node node node script node node script script load],docs.first(12)
  end

  def test_serwer_wspolny
    page[:server] = <<~RUBY
      storage['starts'] = storage.fetch('starts',0)+1
      storage['beats'] = 0
      set_interval(200) { storage['beats'] += 1 }
      on_open { |c| c.append({tag: 'b', text: 'Wita bot'}, to: 'echo') }
      on_message do |c,value|
        c.send_data("Ty: " + value)
        broadcast_append({tag: 'p',text: value})
      end
      on_close { |c| storage['closed'] = storage.fetch('closed',0)+1 }
    RUBY
    one = open_page
    two = second_tab
    storage = @core.store.data['services'][page[:origin]]
    assert_equal 1,storage['starts']
    [one,two.view].each { |v| assert_equal 'Wita bot',v.document.query_selector('#echo > b').text_content }
    beats = storage['beats']
    one.send_data('hej')
    @clock.advance(400)
    assert_equal beats+1,storage['beats']
    assert_equal 'Ty: hej',one.document.get_element_by_id('echo').text_content
    [one,two.view].each { |v| assert_equal 'hej',v.document.body.last_child.text_content }
    @tab.close
    assert_equal 1,storage['closed']
    assert_equal 1,@core.servers.size
    two.close
    assert_equal 2,storage['closed']
    assert_empty @core.servers
    last = storage['beats']
    @clock.advance(500)
    assert_equal last,storage['beats']
  end

  def test_osobne_zakresy
    page[:scripts] = ['COLOR = "A"; @v = 1; local = 2; def emit; COLOR + @v.to_s; end']
    first = open_page
    page[:scripts] = ['COLOR = "B"; @v = 3; local = 4; def emit; COLOR + @v.to_s; end']
    second = second_tab.view
    [first,second].each do |v|
      v.command(t: 'eval',code: 'document.title = emit + local.to_s; console.log(self == window)')
    end
    assert_equal 'A12',first.title
    assert_equal 'B34',second.title
    assert_equal 2,messages.count { |m| m[:level] == 'log' && m[:text] == 'true' }
    refute Window.const_defined?(:COLOR,false)
    first.script('system("true")')
    assert_includes messages.last[:text],'Niedozwolona'
  end

  def test_ramki_i_przeklamanie
    @clock.mode = 'sim'
    flipped = false
    @net.corrupt = lambda do |bytes|
      unless flipped
        original = Crypto.sha(Crypto.decrypt(bytes))
        # Wybierz zmianę bitu danych bez kolizji i bez naruszania dopełnienia.
        bytes.size.times do |i|
          copy = bytes.dup
          copy.setbyte(i,copy.getbyte(i)^1)
          begin
            next if Crypto.sha(Crypto.decrypt(copy)) == original
          rescue KeyError, RuntimeError
            next
          end
          flipped = true
          break bytes = copy
        end
      end
      bytes
    end
    @tab.navigate(URL)
    @clock.advance(2000)
    assert flipped
    assert_equal 'Próba głosu',@tab.view.document.query_selector('h1').text_content
    records = @net.pdus.values
    bad = records.find { |p| p[:summary].include?('niezgodna suma') }
    refute_nil bad
    ok = records.find { |p| p[:title] == 'DANE' && p[:summary].include?('Dostarczy') && p[:plain].include?('preamble:') }
    assert_equal %w[Kabel Ramka Pakiet Strumień RSA-3 Treść],ok[:layers].map { |l| l[:name] }
    assert_equal bad[:layers][3],ok[:layers][3]
    assert_match(/\A[0-3]+\z/,ok[:cipher])
    assert_equal ok[:plain].bytesize*4,ok[:cipher].size
    assert records.any? { |p| p[:summary].include?('Przekaże do') }
    assert records.any? { |p| p[:title] == 'ACK' && p[:layers][3][:fields].to_h.key?('Potwierdzenie') }
    %w[ARP NAZWA PYTANIE].each { |k| assert records.any? { |p| p[:title] == k && !p[:plain].empty? } }
    assert records.any? { |p| p[:layers][1][:fields].to_h['Cel'] == '6-6-6-6-6' }
    macs = @net.nodes.values.flat_map { |d| d[:ports].map { |port| port[:mac] } }
    assert_equal macs.uniq,macs
    assert macs.all? { |m| /\A[0-6](?:-[0-6]){4}\z/.match?(m) && m != Network::BROADCAST }
    pair = (0..254).find { |x| Crypto.sha(x.chr) == Crypto.sha((x^1).chr) }
    refute_nil pair
    refute @net.invalid?(kind: 'DANE',payload: Crypto.encrypt((pair^1).chr),sha: Crypto.sha(pair.chr))
  end

  def test_nazwa_wybor_i_router_zagniezdzony
    @core.edit(t: 'service_add',dir: 'proba',id: 'pc5')
    @tab.switch('pc6')
    @clock.advance(300)
    @tab.navigate('> proba stacja lab')
    msg = messages.find { |m| m[:t] == 'ask' }
    assert_equal 'lab',msg[:from]
    @client.handle(t: 'answer',id: msg[:id],value: true)
    @clock.advance(900)
    assert_equal 'streaming',@tab.state[:state]
    @core.edit(t: 'configure',id: 'pc5',name: 'duet')
    @core.edit(t: 'add',kind: 'pc')
    @core.edit(t: 'configure',id: 'pc9',name: 'duet')
    @core.edit(t: 'connect',a: 'r5',b: 'pc9')
    @clock.advance(500)
    router = @net.nodes['r5']
    entries = router[:names].select { |n| n[:word] == 'duet' }
    assert_equal 2,entries.size
    assert_equal %w[accepted rejected],entries.map { |n| n[:state] }.sort
    old,newer = entries.sort_by { |n| n[:from] }
    @core.decision(router,newer,'accepted')
    @core.decision(router,old,'accepted')
    assert_equal 'rejected',newer[:state]
    @core.decision(router,newer,'pending')
    open_page('> proba duet lab')
    @core.decision(router,old,'rejected')
    @tab.navigate('> proba duet lab')
    assert_equal newer[:address],messages.find { |m| m[:t] == 'ask' }[:address]
  end

  def test_nawigator
    view = open_page
    assert_equal 'pc1',view.navigator.device
    before = view.performance.now
    @clock.advance(15)
    assert_in_delta 15,view.performance.now-before
    view.script('open("> proba me izbi")')
    assert_equal 2,messages.select { |m| m[:t] == 'tabs' }.last[:tabs].size
  end

  def test_selektory_i_zdarzenia
    v = open_page
    d = v.document
    button = d.query_selector('body > h1:first-child + button:nth-child(2)')
    assert_equal 'stuk',button.id
    assert_equal 'echo',d.query_selector('h1 ~ p:last-child:not(.ukryty)').id
    assert_nil d.query_selector('button:not(#stuk)')
    button.dataset[:row_id] = 7
    assert_equal '7',button['data-row-id']
    assert_equal '7',button.dataset.rowId
    button.insert_adjacent_yaml('afterend',"--- {tag: span, class: abc}\n")
    assert_equal d.get_elements_by_tag_name('span'),d.get_elements_by_class_name('abc')
    assert_equal 'span',button.next_sibling.tag
    order = []
    button.on_click = ->(e) { order << e.target }
    d.add_event_listener('click',once: true) { |e| order << e.current_target }
    v.add_event_listener('click') { |e| order << e.current_target }
    e = button.click
    assert_nil e.current_target
    button.click
    assert_equal [button,d,v.window,button,v.window],order
    button.on_click { |event| event.stop_immediate_propagation }
    button.add_event_listener('click') { flunk 'Nie zatrzymano obsługi' }
    button.click
    assert_equal 5,order.size
  end

  def test_przerwany_zapis_nie_zostawia_dziury
    page[:server] = <<~RUBY
      on_message do |c, value|
        c.send_data(value)
      end
    RUBY
    view = open_page
    stream = @tab.stream
    down = stream.instance_variable_get(:@channels)[:down]
    seq = down[:seq]
    orig = Crypto.method(:encrypt)
    fired = false
    Crypto.define_singleton_method(:encrypt) do |part|
      if !fired && part.bytesize > 8
        fired = true
        raise Timeout::Error, 'injected'
      end
      orig.call(part)
    end
    begin
      stream.write(:down, {'message'=>'dziura-' + 'Z'*200})
    rescue Timeout::Error
    ensure
      Crypto.define_singleton_method(:encrypt, orig)
    end
    assert_equal seq, down[:seq]
    assert_empty down[:pending]
    view.send_data('po-dziurze')
    @clock.advance(800)
    assert_equal 'po-dziurze', view.document.get_element_by_id('echo').text_content
  end

  def test_limit_skryptu_nie_urywa_wysylania
    page[:server] = <<~RUBY
      on_message do |c, value|
        if value == 'wolno'
          t0 = Process.clock_gettime(Process::CLOCK_MONOTONIC)
          x = 0
          while Process.clock_gettime(Process::CLOCK_MONOTONIC) - t0 < 0.12
            x += 1
          end
          c.send_data('po-limicie')
        else
          c.send_data(value)
        end
      end
    RUBY
    view = open_page
    orig = Crypto.method(:encrypt)
    Crypto.define_singleton_method(:encrypt) do |part|
      sleep 0.05 if part.include?('po-limicie')
      orig.call(part)
    end
    begin
      view.send_data('wolno')
      @clock.advance(800)
    ensure
      Crypto.define_singleton_method(:encrypt, orig)
    end
    assert_equal 'po-limicie', view.document.get_element_by_id('echo').text_content
    view.send_data('dalej')
    @clock.advance(800)
    assert_equal 'dalej', view.document.get_element_by_id('echo').text_content
  end

  def test_zalegly_interval_zlewa_sie
    n = 0
    view = open_page
    view.set_interval(5) { n += 1 }
    @clock.advance(40)
    assert_equal 1, n
  end
end
