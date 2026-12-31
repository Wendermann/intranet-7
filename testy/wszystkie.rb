Dir.chdir(File.expand_path('..',__dir__))
require 'minitest/autorun'
require 'tmpdir'
require 'open3'
require_relative '../rdzen/demon'
require_relative 'gniazdo'
require_relative 'test_pdu'

class PodstawyTest < Minitest::Test
  def test_rsa_sha
    assert_equal (0..5).to_a, (0..5).map { |m| Crypto.power(m,3) }
    bytes = (0..255).to_a.pack('C*')
    assert_equal 384,Crypto.encrypt(bytes).bytesize
    assert_equal '0000010100110000',Crypto.encrypt("\x1b").unpack1('B*')
    assert_equal 'abc',Crypto.decrypt(Crypto.encrypt('abc'))
    assert_equal bytes,Crypto.decrypt(Crypto.encrypt(bytes))
    assert_equal [0,1,2,3],(0..100).map { |n| Crypto.sha(n.to_s) }.uniq.sort
    assert_equal 2,Crypto.sha('')
    assert_equal 2,Crypto.sha('abc')
    assert_equal 3,Crypto.sha('izbi')
    assert_equal 3,Crypto.sha(['aff08813c4e4323a19c2a8c7f629a85143963b70'].pack('H*'))
    rng = Random.new(11)
    40.times do
      sample = rng.bytes(rng.rand(0..900))
      copy = sample.dup
      digest = Crypto.sha(sample)
      sample.replace(rng.bytes(8))
      assert_equal digest,Crypto.sha(copy)
      assert_equal copy,Crypto.decrypt(Crypto.encrypt(copy))
    end
    cert = Crypto.cert('izbi')
    assert Crypto.valid?(cert,'izbi')
    refute Crypto.valid?(cert.merge(signature: cert[:signature]^1),'izbi')
  end

  def test_adresy
    assert Address.valid?('3.0.6.1.2'+':4'*2000)
    refute Address.valid?('3.0.6.1.2:0')
    refute Address.valid?('1.2.3.4.7')
    used = []
    50.times do |i|
      a = Address.allocate(used,i.even? ? 'router' : 'pc')
      assert Address.free?(a,used)
      used << a
    end
    assert_equal %w[1 2 3 4 5 6:2],used.first(6)
    assert_equal '3',Address.page('3:0',0)
    assert_nil Address.page('3',1)
    assert_equal 100,100.times.map { |i| Address.page('4:0',i) }.uniq.size
    assert_raises(RuntimeError) { Address.grants('3:0:2') }
  end
end

class SymulacjaTest < Minitest::Test
  URL = '> proba me izbi'
  def page
    @core.catalog.pages.find { |p| p[:device] == 'pc6' && p[:word] == 'proba' } or flunk "Brak #{URL}"
  end
  def setup
    @dir = Dir.mktmpdir
    @core = Core.new(@dir)
    @net,@clock = @core.net,@core.clock
    @client = Client.new(@core)
    @client.handle(t: 'hello',app: 'browser',device: 'pc1')
    @tab = @client.instance_variable_get(:@tabs).values.first
  end
  def teardown = FileUtils.remove_entry(@dir)
  def messages
    @client.out.slice!(0..).lines.map { |l| JSON.parse(l.delete_prefix('--- '),symbolize_names: true) }
  end
  def open_page(url = URL)
    @tab.navigate(url)
    @clock.advance(1300)
    assert_equal 'streaming',@tab.state[:state],@tab.state[:status]
    @tab.view
  end
  def test_exe_w_strumieniu
    @clock.mode = 'sim'
    view = open_page
    docs = messages.select { |m| m[:t] == 'doc' && m[:head].include?('program: glos.exe') }
    assert_operator docs.size,:>=,1
    assert @net.pdus.values.any? { |p| p[:plain].include?('program: glos.exe') }
    view.command(t: 'event',node: view.document.get_element_by_id('stuk').uid,type: 'click')
    assert_equal 'EXE · MIDI 60',view.document.query_selector('small').text_content
    frame = messages.find { |m| m[:t] == 'frame' }
    assert_equal [48,9,216],[frame[:w],frame[:h],frame[:px].size]
  end
  def test_blad_exe_nie_zamyka_karty
    view = open_page
    bad = PE.encode([0xffffffff].pack('V'),"\0".b,{'run'=>PE::TEXT},{})
    view.programs.receive('program'=>'bad.exe','offset'=>0,'last'=>true,'base64'=>[bad].pack('m0'))
    messages
    view.script("Exe.instantiate_streaming('bad.exe') { |x| x.exports.run }")
    assert_includes messages.last[:text],RV64::BAD
    view.script("console.log('dalej')")
    assert_equal 'dalej',messages.last[:text]
  end
  def test_lost
    @clock.mode = 'sim'
    lost = %w[SUB CERT DANE ACK]
    @net.loss = ->(k) { lost.delete(k) }
    @tab.navigate(URL)
    @clock.advance(4000)
    assert_empty lost
    assert_equal 'streaming',@tab.state[:state]
    assert_equal 'ok',@tab.state[:secure]
    assert_operator @tab.state[:docs],:>=,2
    assert @tab.view.document.body.text_content.include?('Takt')
    pdu = @net.pdus.values.find { |p| !p[:cipher].empty? }
    assert_operator pdu[:layers].size,:>=,3
    assert_includes pdu[:plain],"---\npreamble:"
    assert @net.arp.key?(%w[pc1 r1])
    refute_empty @net.learned['s1']
  end
  def test_certyfikat
    page[:bad] = true
    @tab.navigate(URL)
    @clock.advance(1000)
    assert_equal 'bad',@tab.state[:secure]
    assert_nil @tab.view
    @tab.command(t: 'continue_insecure')
    @clock.advance(500)
    assert @tab.view
  end
  def test_nazwy
    @clock.advance(200)
    refute @net.nodes['r3'][:names].any? { |n| n[:word] == 'stacja' }
    assert @net.nodes['r5'][:names].any? { |n| n[:word] == 'stacja' }
    @core.edit(t: 'service_add',id: 'pc2',dir: 'proba')
    @tab.navigate('> proba me pl')
    root = messages.find { |m| m[:t] == 'ask' }
    assert_equal 'pl',root[:word]
    @client.handle(t: 'answer',id: root[:id],value: true)
    ask = messages.find { |m| m[:t] == 'ask' }
    assert_equal 'me',ask[:word]
    assert_equal 'me',ask[:from]
    assert_nil ask[:current]
    @client.handle(t: 'answer',id: ask[:id],value: false)
    assert_equal 'error',@tab.state[:state]
    @clock.advance(11_000)
    @tab.navigate('> proba me pl')
    assert_equal 'Nazwa odrzucona',@tab.state[:status]
    @core.edit(t: 'name_decision',id: 'pc1',word: 'me',address: ask[:address],state: 'pending')
    @tab.navigate('> proba me pl')
    @client.handle(t: 'answer',id: messages.find { |m| m[:t] == 'ask' }[:id],value: true)
    @clock.advance(500)
    assert_equal 'streaming',@tab.state[:state]
  end
  def test_url
    text = 'raise("nie"); $wykonano = true; /[\\/'
    $wykonano = false
    @tab.navigate(text)
    assert_equal 'search',@tab.state[:state]
    @tab.navigate('> '+text)
    @clock.advance(2000)
    refute $wykonano
    assert_equal 'error',@tab.state[:state]
    page[:word] = "x\u00a0y\tz"
    open_page("> x\u00a0y\tz me izbi")
    open_page('> 3.0.6.1.2:2:3')
    ["a\nb","\r","\xff".b,"\v","\f","\u0085","\u2028","\u2029"].each do |bad|
      @tab.navigate(bad)
      assert_equal 'Niepoprawny URL',@tab.state[:status]
    end
  end
  def test_topologia
    tr = Client.new(@core)
    tr.handle(t: 'hello',app: 'tracer')
    tr.handle(t: 'set_mode',mode: 'sim')
    assert_equal false,@clock.playing
    first = @clock.queue.first[0]
    tr.handle(t: 'step')
    assert_equal first,@clock.now
    assert_includes tr.out,'"events"'
    @core.edit(t: 'add',kind: 'switch')
    2.times { @core.edit(t: 'connect',a: 's1',b: 'switch1') }
    assert @net.links.values.last[:blocked]
    @core.edit(t: 'route_add',id: 'r1',via: 'r4',prefix: '3.0.6.1.2')
    assert_equal 'r4',@net.next_hop('r1','pc6')
    @core.edit(t: 'route_remove',id: 'r1',index: 0)
    assert_equal 'r2',@net.next_hop('r1','pc6')
    @core.edit(t: 'add',kind: 'router')
    assert_equal 'router#1',@net.nodes['router1'][:name]
    @core.edit(t: 'connect',a: 'r5',b: 'router1')
    assert_equal 'r5',@net.nodes['router1'][:parent]
    @core.edit(t: 'service_grant',id: 'pc6',index: 0,grant: '4')
    pc6 = @core.catalog.pages.select { |p| p[:device] == 'pc6' }
    assert_equal ['3.0.6.1.2:2:4'],pc6.map { |p| p[:address] }
    refute_empty @core.catalog.pages.reject { |p| p[:device] == 'pc6' }
    assert_raises(RuntimeError) { @core.edit(t: 'service_grant',id: 'pc6',index: 0,grant: '4:0 4:3') }
    @client.handle(t: 'new_tab')
    addresses = @client.instance_variable_get(:@tabs).values.map(&:source)
    assert_equal 2,addresses.uniq.size
    assert addresses.all? { |a| Address.valid?(a) }
  end
  def test_zmiana_sieci_w_locie
    @tab.navigate(URL)
    @clock.advance(135)
    @core.edit(t: 'remove',id: 'pc6')
    @clock.advance(4000)
    assert_equal 'error',@tab.state[:state]
    @core.edit(t: 'add',kind: 'router')
    @core.edit(t: 'add',kind: 'pc')
    @core.edit(t: 'connect',a: 'router1',b: 'pc6')
    assert @net.nodes['router1'][:root]
    assert Address.valid?(@net.nodes['pc6'][:address])
    @core.edit(t: 'configure',id: 'router1',address: '5.4.3.2.1')
    assert_equal '5.4.3.2.1:2',@net.nodes['pc6'][:address]
    @core.edit(t: 'save',name: 'próba')
    @core.edit(t: 'reset')
    @core.edit(t: 'load',name: 'próba')
    assert_equal '5.4.3.2.1:2',@core.net.nodes['pc6'][:address]
  end
  def test_dom
    view = open_page
    doc = view.document
    root = doc.body
    btn = doc.query_selector('body button#stuk')
    phases = []
    root.add_event_listener('click',capture: true) { |e| phases << e.event_phase }
    btn.add_event_listener('click') { |e| phases << e.event_phase; e.prevent_default }
    doc.add_event_listener('click') { |e| phases << e.event_phase }
    assert btn.click.default_prevented
    assert_equal [1,2,3],phases
    assert_equal 'Stuknięcia: 1',btn.text_content
    view.command(t: 'eval',selected: btn.uid,code: 'selected.value = taps + 1')
    assert_equal 2,btn.value
    assert_equal 1,btn.wire[:vr]
    btn.add_event_listener('click') { |e| e.stop_propagation }
    btn.click
    assert_equal [1,2],phases.last(2)
    node = doc.create_element('span')
    node.class_list.add('a','b')
    root.prepend(node)
    assert_equal node,doc.query_selector('.b')
    node.inner_yaml = "--- tekst\n--- drugi\n"
    assert_equal 'tekstdrugi',node.text_content
    node.outer_yaml = "---\ntag: p\nid: nowy\n"
    assert_equal 'nowy',root.first_child.id
    root.first_child.remove
    assert_nil doc.get_element_by_id('nowy')
    changes = []
    observer = MutationObserver.new { |records| changes.concat(records) }
    observer.observe(root,subtree: true,attributes: true)
    btn['title'] = 'tytuł'
    @clock.advance(3)
    assert_equal 'title',changes.first[:attribute_name]
    observer.disconnect
    assert_raises(RuntimeError) { view.fetch('x') }
    assert_equal URL,view.location.href
    assert_equal 2,view.history.length
    view.history.back
    assert_equal 'start',@tab.state[:state]
    view.history.forward
    @clock.advance(500)
    assert_equal URL,@tab.state[:url]
  end
  def test_timers
    v = open_page
    calls = []
    id = v.set_interval(5) { calls << 'i' }
    v.set_timeout(11) { v.clear_interval(id) }
    v.request_animation_frame { calls << 'r' }
    @clock.advance(40)
    assert_equal %w[i r],calls
    node = v.document.create_element('canvas')
    node['w'],node['h'] = 3,1
    node.canvas.pixel(0,0,6)
    node.canvas.pixel(1,0,6)
    node.canvas.present
    assert_equal 'wA',messages.last[:px]
    v.prompt('Co?') { |s| calls << s }
    @client.handle(t: 'answer',id: messages.last[:id],value: 'tak')
    assert_equal 'tak',calls.last
    v.command(t: 'eval',code: 'loop {}')
    assert_includes messages.last[:text],'limit czasu'
  end
  def test_trwalosc
    view = open_page
    view.document.query_selector('button').click
    @clock.advance(500)
    @client.handle(t: 'favorite',title: 'Próba',url: URL,on: true)
    @core.edit(t: 'move',id: 'pc2',x: 123,y: 789)
    @core.persist
    other = Core.new(@dir)
    assert_equal 789,other.net.nodes['pc2'][:y]
    data = other.store.data
    assert_equal URL,data['favorites'].first['url']
    assert_equal URL,data['history'].first['url']
    assert_equal 1,data['local'].values.first['taps']
    assert_equal 1,data['services'].values.first['total']
  end
end

require_relative 'odbior'
require_relative 'szukanie'
require_relative 'strony'
require_relative 'preambula'
require_relative 'glos'
require_relative 'exe'
require_relative 'qemu'
require_relative 'obciazenie'
require_relative 'kod'
require_relative 'telewizja'
require_relative 'koncert'
require_relative 'swiatynia'
require_relative 'centrum'
