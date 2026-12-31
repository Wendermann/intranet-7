# Telewizja i kino: wspólny zegar, zgodna prognoza, taśma S7 i cisza na ukrytej karcie.
class SymulacjaTest
  def guest(device)
    client = Client.new(@core)
    client.handle(t: 'hello',app: 'browser',device:)
    [client,client.instance_variable_get(:@tabs).values.first]
  end
  def visit(tab,url)
    allow('pc1','pc7')
    tab.navigate(url)
    walk(4000)
    assert_equal 'streaming',tab.state[:state],tab.state[:status]
    tab.view
  end
  # Zegar idzie małymi krokami jak w rdzeniu: zaległe odpalenia timera zlewają się w jedno.
  def walk(ms) = (ms/50).times { @clock.advance(50) }
  def parts(view,css) = view.document.query_selector_all(css)

  def test_telewizja_nadaje_wszystkim_to_samo
    a = visit(@tab,'> telewizja nadajnik izbi')
    b = visit(guest('pc7').last,'> telewizja nadajnik izbi')
    7.times do |ch|
      [a,b].each { |view| view.script("jump(#{ch})") }
      walk(1500)
      [a,b].each { |view| assert_equal ch,view.document.get_element_by_id('glass')['chan'] }
      %w[show talk].each do |id|
        left,right = [a,b].map { |view| view.document.get_element_by_id(id) }
        assert_equal left.children.map(&:text_content),right.children.map(&:text_content),"kanał #{ch}, #{id}"
      end
    end
    assert_empty messages.select { |m| m[:level] == 'error' }
  end
  # Dwa urządzenia na efektach i na filmie: te same piksele w tych samych chwilach.
  def test_dwa_urzadzenia_maja_te_sama_klatke
    allow('pc1','pc7')
    other,tab = guest('pc7')
    [['> telewizja nadajnik izbi',[2,3,4,5]],['> kino nadajnik izbi',[nil]]].each do |url,channels|
      views = [visit(@tab,url),visit(tab,url)]
      channels.each do |ch|
        views.each { |view| view.script("jump(#{ch})") } if ch
        walk(2500)
        a = []
        # Kino gra według zegara ściennego, więc test może trafić na przerwę: czekaj na film.
        20.times do
          [@client,other].each { |c| c.out.clear }
          walk(1500)
          a,b = [@client,other].map { |c| c.out.lines.map { |l| JSON.parse(l.delete_prefix('--- ')) }.select { |m| m['t'] == 'frame' }.map { |m| m.values_at('px','palette') } }
          assert_equal a,b,"#{url} #{ch}"
          break if a.uniq.size > 8
        end
        assert_operator a.uniq.size,:>,8,"#{url} #{ch}"
      end
    end
  end
  def test_prognoza_sie_sprawdza
    view = visit(@tab,'> telewizja nadajnik izbi')
    view.script('jump(1)')
    walk(1500)
    3.times do
      soon = parts(view,'#show b').map { |n| [n['next_kind'],n['next_wet']] }
      assert_equal 4,soon.size
      walk(49_000)
      assert_equal soon,parts(view,'#show b').map { |n| [n['kind'],n['wet']] }
    end
  end
  def test_ukryta_karta_milczy
    { '> telewizja nadajnik izbi'=>'jump(3)','> kino nadajnik izbi'=>'1' }.each do |url,code|
      view = visit(@tab,url)
      view.script(code)
      @clock.advance(2500)
      @client.handle(t: 'visibility',on: false)
      @clock.advance(300)
      messages
      walk(20_000)
      assert_empty messages.map { |m| m[:t] } & %w[frame notes],url
      @client.handle(t: 'visibility',on: true)
      messages
      heard = []
      (20_000/50).times do
        @clock.advance(50)
        heard.concat(messages)
        break if heard.any? { |m| m[:t] == 'notes' }
      end
      assert_includes heard.map { |m| m[:t] },'notes',url
    end
  end
  def test_kino_sadza_wszystkich_w_jednej_sali
    a = visit(@tab,'> kino nadajnik izbi')
    b = visit(guest('pc7').last,'> kino nadajnik izbi')
    @clock.advance(300)
    seats = [a,b].map { |view| parts(view,'#crowd section').map { |n| [n['x'],n['y']] } }
    assert_equal 6,seats[0].size
    assert_equal seats[0],seats[1]
    assert_equal seats[0],seats[0].uniq
    a.script("send_data('op'=>'fly','x'=>300,'y'=>-100)")
    @clock.advance(300)
    assert_equal [300,-100],[parts(b,'#crowd section')[4]['x'],parts(b,'#crowd section')[4]['y']]
    a.script("send_data('op'=>'fly','x'=>'x','y'=>nil)")
    @clock.advance(200)
    assert_equal 'streaming',@tab.state[:state]
  end
  def test_projektor_odtwarza_filmy
    exe = File.binread('strony/kino/projektor.exe')
    %w[rozbieg osemka dziesiatka cma].each do |name|
      film = JSON.parse(File.read("strony/kino/filmy/#{name}.json"))
      x = Programs::Instance.new(exe)
      frames = 0
      film['parts'].each do |part|
        data = part.unpack1('m0')
        x.memory.write(x.exports.reel,data)
        at = 0
        while at < data.bytesize
          at = x.exports.advance(at,data.bytesize)
          assert_operator at,:>,0
          frames += 1
        end
      end
      assert_equal film['long']/film['step'],frames
      assert_match(/\A[A-Za-w]{28800}\z/,x.memory.read(x.exports.show(frames),28_800))
      assert film['long'].between?(20_000,40_000) || name == 'rozbieg'
    end
    names = [Dir.home,File.basename(Dir.home)]
    Dir['strony/{telewizja,kino}/**/*.*'].each { |f| names.each { |n| refute_includes File.binread(f),n.b,f } }
  end
end
