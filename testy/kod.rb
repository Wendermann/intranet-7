class SymulacjaTest
  KOD_WORDS = {
    exit: '#{exit!}',
    script: '<script>alert(7)</script>',
    drop: "';DROP\u00A0TABLE\u00A0septety;--",
    nbsp: "septet\u00A07",
    em: "septet\u20037"
  }.freeze
  KOD_TITLES = {
    exit: 'Wyłącznik bez skutku',
    script: 'Znacznik z teatrzyku',
    drop: 'Szuflada septetów',
    nbsp: 'Bliźniak twardy',
    em: 'Bliźniak długi'
  }.freeze

  def kod_url(word) = "> #{word} kod wp"

  def open_kod(word, device = 'pc1')
    @tab.switch(device) unless @tab.state[:device] == device
    open_page(kod_url(word))
  end

  def test_kod_z_innej_sieci_nic_nie_wykonuje
    allow('pc1')
    $kod_wykonano = false
    KOD_WORDS.each do |key, word|
      view = open_kod(word)
      assert_equal 'streaming', @tab.state[:state], @tab.state[:status]
      assert_equal KOD_TITLES[key], @tab.state[:title]
      assert_equal kod_url(word), view.location.href
      refute_includes view.document.body.text_content, 'Niedozwolona'
    end
    refute $kod_wykonano
    view = open_kod(KOD_WORDS[:exit])
    view.script('begin; exit!; rescue Exception; console.log("zlapane"); end')
    assert_includes console_text, 'zlapane'
    view.script('alert(7)')
    asked = messages.reverse.find { |m| m[:t] == 'ask' }
    assert_equal 'alert', asked[:kind]
    assert_equal '7', asked[:message].to_s
  end

  def test_kod_wyszukiwarka_i_tasma
    allow('pc1', 'pc12')
    @clock.advance(400)
    {
      'wyłącznik' => kod_url(KOD_WORDS[:exit]),
      'teatrzyku' => kod_url(KOD_WORDS[:script]),
      'szuflada' => kod_url(KOD_WORDS[:drop]),
      'bliźniak twardy' => kod_url(KOD_WORDS[:nbsp]),
      'bliźniak długi' => kod_url(KOD_WORDS[:em])
    }.each do |query, url|
      @tab.navigate(query)
      @clock.advance(800)
      found = messages.select { |m| m[:t] == 'search' }.last
      urls = found[:results].map { |r| r[:url] }
      assert_includes urls, url, query
    end
    @tab.switch('pc12')
    view = open_page('> taśma')
    @clock.advance(1_200)
    belt = view.document.get_element_by_id('belt').text_content
    KOD_TITLES.each_value { |title| assert_includes belt, title[0, 24] }
  end

  def test_kod_blizniak_odwrotna_spacja
    allow('pc1')
    nbsp = open_kod(KOD_WORDS[:nbsp])
    assert_equal 'Bliźniak twardy', @tab.state[:title]
    assert_includes nbsp.document.body.text_content, 'U+00A0'
    refute_includes nbsp.document.get_element_by_id('mark').text_content, 'U+2003'
    em = open_kod(KOD_WORDS[:em])
    assert_equal 'Bliźniak długi', @tab.state[:title]
    assert_includes em.document.body.text_content, 'U+2003'
    refute_equal kod_url(KOD_WORDS[:nbsp]), em.location.href
    @tab.navigate(kod_url(KOD_WORDS[:nbsp]))
    @clock.advance(1_300)
    assert_equal 'Bliźniak twardy', @tab.state[:title]
    refute_equal 'Bliźniak długi', @tab.state[:title]
    spaced = "> septet 7 kod wp"
    @tab.navigate(spaced)
    @clock.advance(1_500)
    refute_equal 'streaming', @tab.state[:state]
  end

  def test_kod_strumien_i_szarpniecie
    allow('pc1')
    view = open_kod(KOD_WORDS[:exit])
    lever = view.document.get_element_by_id('lever')
    lever.dispatch_event('pull', dx: 0, dy: 80)
    @clock.advance(400)
    assert_equal '1', lever['down'].to_s
    assert_includes view.document.get_element_by_id('tally').text_content, '1'
    @clock.advance(1_800)
    assert_includes view.document.get_element_by_id('pulse').text_content, 'Tętno'
  end
end
