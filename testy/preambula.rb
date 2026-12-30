class SymulacjaTest
  def previews = messages.select { |m| m[:t] == 'preamble' }

  def first_document
    500.times do
      return if @tab.state[:docs] == 1
      @clock.step
    end
    flunk 'Nie dostarczono pierwszego dokumentu'
  end

  def test_pierwsza_preambula_i_zgodnosc
    @clock.advance(200)
    @tab.navigate(URL)
    assert_empty previews
    first_document
    first = messages
    assert_includes first.find { |m| m[:t] == 'doc' }[:head],"---\npreamble:"
    intro = first.find { |m| m[:t] == 'preamble' }
    assert_equal %w[server first],intro.values_at(:origin,:comparison)
    assert_includes intro[:root].to_s,'Strojenie'
    assert_includes intro[:source],'stage.orbit'
    assert_nil @tab.view
    @clock.advance(900)
    messages
    @tab.command(t: 'reload')
    assert_equal 'none',@tab.state[:secure]
    cached = previews.fetch(0)
    assert_equal 'cache',cached[:origin]
    assert_equal intro[:root],cached[:root]
    first_document
    same = previews.fetch(0)
    assert_equal 'same',same[:comparison]
    refute same.key?(:root), 'zgodność nie może resetować animacji'
    assert_equal 'ok',@tab.state[:secure]
  end

  def test_zmiana_po_dostarczeniu
    Dir.chdir(@dir) do
      FileUtils.mkdir_p('strony/proba')
      File.write('strony/proba/site.yaml',"pages: [{word: proba, file: page.yaml, preamble: intro.yaml}]\n")
      File.write('strony/proba/page.yaml',"--- {tag: p, text: Treść}\n")
      File.write('strony/proba/intro.yaml',"--- {tag: p, text: Strojenie}\n")
      @core.edit(t: 'service_grant',id: 'pc6',index: 0,grant: '3:0')
    end
    open_page
    messages
    old = Store.new(@dir).data['preambles'].values.first
    File.write("#{@dir}/strony/proba/intro.yaml","--- {tag: h1, text: Nowy sygnał}\n")
    @tab.command(t: 'reload')
    assert_includes previews.fetch(0)[:root].to_s,'Strojenie'
    assert_equal [old],Store.new(@dir).data['preambles'].values
    first_document
    changed = previews.fetch(0)
    assert_equal %w[server replaced],changed.values_at(:origin,:comparison)
    assert_includes changed[:root].to_s,'Nowy sygnał'
    assert_nil @tab.view
    raw = Store.new(@dir).data['preambles'].values.fetch(0)
    assert_equal page[:preamble].call,YAML.safe_load(raw)['preamble']
    @tab.command(t: 'reload')
    assert_includes previews.fetch(0)[:root].to_s,'Nowy sygnał'
  end

  def test_twardy_reload_i_wyczyszczenie
    open_page
    messages
    page[:preamble] = -> { {'yaml'=>"--- {tag: p, text: po zmianie}\n",'style'=>'','until'=>'content'} }
    @client.handle(t: 'reload',tab: @tab.state[:id],hard: true)
    assert_empty previews
    first_document
    assert_equal 'hard',previews.fetch(0)[:comparison]
    @tab.command(t: 'reload')
    assert_includes previews.fetch(0)[:root].to_s,'po zmianie'
    @client.handle(t: 'clear_history')
    saved = Store.new(@dir).data
    assert_empty saved['history']
    assert_empty saved.fetch('preambles',{})
    @tab.command(t: 'reload')
    assert_empty previews
  end

  def test_inne_urzadzenie_i_inna_strona
    open_page
    messages
    @tab.navigate('> ⑦ me izbi')
    @clock.advance(900)
    assert_empty previews
    @tab.switch('pc2')
    @tab.navigate(URL)
    assert_empty previews
    @tab.switch('pc1')
    messages
    @core.edit(t: 'configure',id: 'pc6',name: 'dawne')
    @core.edit(t: 'configure',id: 'pc10',name: 'me')
    @core.edit(t: 'service_add',id: 'pc10',dir: 'proba')
    @clock.advance(300)
    messages
    @tab.navigate(URL)
    assert_empty previews
    first_document
    assert_equal 'first',previews.fetch(0)[:comparison]
  end

  def test_przerwane_polaczenie
    open_page
    messages
    @net.loss = ->(kind) { kind == 'SUB' }
    @tab.command(t: 'reload')
    assert_equal 'cache',previews.fetch(0)[:origin]
    @clock.advance(12_001)
    assert_equal 'error',@tab.state[:state]
    assert_equal 'none',@tab.state[:secure]
    assert_nil @tab.view
    @net.loss = nil
    @clock.advance(1000)
    assert_equal 'error',@tab.state[:state]
  end

  def test_pokaz_tresc_dopiero_z_dom
    %w[content load].each do |mode|
      intro = page[:preamble].call.merge('until'=>mode)
      page[:preamble] = -> { intro }
      @tab.navigate(URL)
      messages
      100.times { |i| @core.tick(15,mode == 'load' ? 2+i*0.015 : i*0.015) }
      out = messages
      dom = out.index { |m| m[:t] == 'dom' && m[:reveal] }
      loaded = out.index { |m| m[:t] == 'doc' && m[:head].include?('load: true') }
      refute_nil dom
      refute_nil loaded
      assert_operator dom,mode == 'load' ? :> : :<,loaded
      assert_includes out[dom][:root].to_s,'Próba głosu'
    end
  end

  def test_odrzucenie_aktywnej_lub_za_duzej_preambuly
    ['--- {tag: a, href: "> proba"}','--- {tag: p, on_click: "exit!"}',
     '--- {tag: exe}', '--- {tag: div, children: [{tag: script, text: "exit!"}]}'].each do |bad|
      assert_raises(RuntimeError) { Preamble.load({'preamble'=>'x'},->(_) { bad }) }
    end
    valid = Preamble.load({'preamble'=>'x'},->(_) { '--- {tag: p, text: OK}' })
    assert_equal 'content',valid['until']
    Dir.chdir(@dir) do
      base = 'strony/proba'
      FileUtils.mkdir_p(base)
      File.write("#{base}/site.yaml","pages: [{word: proba, file: page.yaml, preamble: intro.yaml}]\n")
      File.write("#{base}/page.yaml","--- {tag: p, text: Treść}\n")
      ['--- {tag: script, text: "local_storage[1] = true"}','a'*2049,'--- ['].each do |bad|
        File.write("#{base}/intro.yaml",bad)
        @core.edit(t: 'service_grant',id: 'pc6',index: 0,grant: '3:0')
        assert_includes page[:site][:status],'Preambuła'
        assert_nil page[:preamble]
        view = open_page
        assert_empty view.local_storage
        assert_equal 'Treść',view.document.body.text_content
        assert_empty previews
      end
    end
  end
end
