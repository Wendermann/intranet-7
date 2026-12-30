class SymulacjaTest
  def peer(device)
    client = Client.new(@core)
    client.handle(t: 'hello', app: 'browser', device:)
    tab = client.instance_variable_get(:@tabs).values.first
    [client, tab]
  end

  def allow(*ids)
    ids.each { |id| @core.edit(t: 'configure', id:, policy: 'all') }
    @clock.advance(400)
  end

  def console_text
    messages.select { |m| m[:t] == 'console' }.map { |m| m[:text].to_s }.join("\n")
  end

  def test_zagniezdzony_run
    allow('pc1')
    @tab.switch('pc12')
    view = open_page('> taśma')
    refute_includes console_text, 'target_thread'
    refute_includes console_text, 'ArgumentError'
    view.script('discover { |places| console.log(places.size) }')
    assert_operator view.document.get_element_by_id('belt').children.size, :>=, 3
    view.script('discover { loop {} }')
    assert_includes console_text, 'limit czasu'
  end

  def test_tasma_widzi_nowa_usluge
    allow('pc1')
    @tab.switch('pc12')
    view = open_page('> taśma')
    before = view.document.get_element_by_id('belt').children.size
    @core.edit(t: 'service_add', id: 'pc2', dir: 'proba')
    @clock.advance(8_000)
    after = view.document.get_element_by_id('belt').children.size
    assert_operator after, :>, before
  end

  def test_karta_w_tle
    view = open_page
    other = second_tab
    @client.handle(t: 'activate', tab: other.state[:id])
    @clock.advance(20)
    assert @tab.hidden?
    refute other.hidden?
    refute @tab.dirty?
    view.script('console.log(document.hidden)')
    assert_equal 'true', messages.reverse.find { |m| m[:level] == 'log' }[:text]
  end

  def test_gips_na_zywo_i_trwalosc
    allow('pc7', 'pc8', 'pc1')
    @tab.switch('pc7')
    one = open_page('> gips')
    _client, tab = peer('pc8')
    tab.navigate('> gips poczta')
    @clock.advance(1_400)
    two = tab.view
    assert two, tab.state[:status]
    one.script(%q{send_data({'op'=>'sign','name'=>'Gość','text'=>'#{exit} <script>zostaje','ink'=>2})})
    @clock.advance(600)
    [one, two].each do |view|
      text = view.document.get_element_by_id('cast').text_content
      assert_includes text, '#{exit} <script>zostaje'
    end
    one.script(%q{send_data({'op'=>'sign','name'=>'Gość','text'=>'za szybko','ink'=>1})})
    @clock.advance(200)
    refute_includes one.document.get_element_by_id('cast').text_content, 'za szybko'
    @clock.advance(7_000)
    one.script(%q{send_data({'op'=>'sign','name'=>'Gość','text'=>'po schnięciu','ink'=>1})})
    @clock.advance(400)
    assert_includes two.document.get_element_by_id('cast').text_content, 'po schnięciu'
    @core.persist
    restarted = Core.new(@dir)
    saved = restarted.store.data['services'].values.find { |s| Array(s['entries']).any? { |e| e['text'].to_s.include?('po schnięciu') } }
    refute_nil saved
  end

  def test_podworko_na_zywo_boty_i_trwalosc
    allow('pc1', 'pc2', 'pc11')
    @tab.switch('pc11')
    one = open_page('> podwórko')
    _client, tab = peer('pc1')
    tab.navigate('> podwórko kamienica')
    @clock.advance(1_400)
    two = tab.view
    assert two, tab.state[:status]
    one.script(%q{send_data({'op'=>'say','text'=>'#{exit} <script> na sznurze'})})
    @clock.advance(500)
    [one, two].each do |view|
      assert_includes view.document.get_element_by_id('yard').text_content, '#{exit} <script> na sznurze'
    end
    @clock.advance(4_000)
    spoken = one.document.get_element_by_id('yard').text_content
    assert spoken.include?('Dozorca') || spoken.include?('Sąsiad') || spoken.include?('Inżynier') || spoken.include?('Ciotka')
    @core.persist
    restarted = Core.new(@dir)
    saved = restarted.store.data['services'].values.find { |s| Array(s['log']).any? { |m| m['text'].to_s.include?('na sznurze') } }
    refute_nil saved
    tab.close
    @tab.close
    @clock.advance(20_000)
    assert_empty @core.servers
  end
end
