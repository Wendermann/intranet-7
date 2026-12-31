# Koncert na łące i kapliczka z ⑨: zgodność partytur, wspólny czas, cisza na ukrytej karcie, wspólna pamięć.
require_relative '../dzwiek/partytura'

class PartyturaTest < Minitest::Test
  def score(dir) = JSON.parse(JSON.generate(Partytura.folder(dir)))

  def test_nuty_sa_z_partytury
    {'strony/koncert/partytura'=>['strony/koncert/nuty.json',2.0],'strony/cirno/partytura'=>['strony/cirno/melodyjka.json',3.6]}.each do |dir,(file,step)|
      fresh = Partytura.folder(dir).map { |part| Partytura.slices(part,step) }
      assert JSON.generate(fresh) == File.read(file),"Uruchom dzwiek/partytura.rb dla #{file}"
    end
  end
  def test_obrazki_sa_z_rysunkow
    Dir.mktmpdir do |dir|
      assert system('ruby','strony/cirno/rysunki/maluj.rb',"#{dir}/o.rb")
      assert File.read("#{dir}/o.rb") == File.read('strony/cirno/obrazki.rb'),'Uruchom strony/cirno/rysunki/maluj.rb'
    end
  end
  # Ósmy stopień, d6, ma paść u solisty pierwszy raz dopiero w apoteozie finału.
  def test_osma_nuta_czeka_na_final
    parts = score('strony/koncert/partytura')
    _,first,second,third, = parts
    sun = third['sections'].find { |s| s['name'] == 'Apoteoza' }
    eighth = ->(part) { part['notes'].select { |n| n[2] == 'skrzypce_solo' && n[3].round == 86 }.map(&:first) }
    assert_empty eighth[first]+eighth[second]
    assert_operator eighth[third].min,:>=,sun['at']-0.05
    assert_includes 360..540,[first,second,third].sum { |p| p['length'] }
    parts.each do |part|
      part['notes'].each { |n| assert n[0] >= 0 && n[1] > 0 && n[4].between?(0,1) && n[0] <= part['length'],n.inspect }
    end
  end
end

class SymulacjaTest
  LAKA = '> koncert łąka wp'
  JEZIORO = '> 7 +2 jp'

  # Nuty z chwilą, o której mają zabrzmieć na zegarze rdzenia.
  def listen(clients,ms)
    heard = clients.map { [] }
    @bases ||= {}
    (ms/50).times do
      @clock.advance(50)
      clients.each_with_index do |client,i|
        client.out.slice!(0..).lines.each do |line|
          m = JSON.parse(line.delete_prefix('--- '))
          next unless m['t'] == 'notes' && m['t0']
          @bases[client] = @clock.now if m['notes'].empty?
          m['notes'].each { |n| heard[i] << [@bases[client]+(m['t0']+n[0])*1000,n[2],n[3]] }
        end
      end
    end
    heard
  end

  def test_koncert_gra_wszystkim_jednoczesnie
    # Odbieraj od początku, bo znacznik czasu przychodzi już podczas ładowania strony.
    allow('pc1','pc7')
    @tab.navigate(LAKA)
    other,tab = guest('pc7')
    listen([@client],24_000)
    assert_equal 'streaming',@tab.state[:state],@tab.state[:status]
    tab.navigate(LAKA)
    a,b = listen([@client,other],24_000)
    assert_operator b.size,:>,80
    from = b.first.first+3000
    # Każda nuta z pierwszego urządzenia ma w drugim bliźniaczkę o tej samej wysokości i chwili.
    b = b.group_by { |_,*note| note }
    sample = a.select { |at,*| at.between?(from,from+12_000) }
    assert_operator sample.size,:>,80
    lost = sample.reject { |at,*note| (b[note] || []).any? { |other_at,*| (other_at-at).abs <= 60 } }
    assert_empty lost
    assert_empty messages.select { |m| m[:level] == 'error' }
  end
  def test_laka_pokazuje_program_i_gosci
    a = visit(@tab,LAKA)
    b = visit(guest('pc7').last,LAKA)
    walk(9000)
    titles = [a,b].map { |view| parts(view,'#sign h1').first.text_content }
    assert_equal %w[Strojenie Strojenie],titles
    assert_equal %w[sołtys młyn gajówka dom ty],parts(b,'#village small').map(&:text_content)
    a.script("send_data('op'=>'blink')")
    walk(200)
    assert_equal 1,parts(b,'#village section')[3]['lamp']
    walk(24_000)
    assert_equal 'I. Allegro energico',parts(a,'#sign h1').first.text_content
    a.script('self.volume = 0')
    assert_equal 0,a.document.get_element_by_id('sock')['vol']
  end
  def test_koncert_i_kapliczka_milkna_po_ukryciu
    [LAKA,JEZIORO].each do |url|
      visit(@tab,url)
      walk(12_000)
      assert_includes messages.map { |m| m[:t] },'notes',url
      @client.handle(t: 'visibility',on: false)
      walk(500)
      assert_includes messages.map { |m| m[:t] },'audio_stop',url
      walk(15_000)
      assert_empty messages.map { |m| m[:t] } & %w[notes mix dom frame],url
      @client.handle(t: 'visibility',on: true)
      walk(8000)
      assert_includes messages.map { |m| m[:t] },'notes',url
    end
  end

  def freeze(view,*numbers)
    numbers.each do |n|
      view.script("leap(2.0,#{n})")
      parts(view,'#pond img').reverse.find { |f| f['face'] == n.to_s && !f['cold'] }.click
    end
    walk(700)
    parts(view,'#sum i').first.text_content
  end
  def test_lekcja_liczenia_do_dziewieciu
    a = visit(@tab,JEZIORO)
    b = visit(guest('pc7').last,JEZIORO)
    a.document.get_element_by_id('start').click
    assert_equal '⑨ × 1',freeze(a,4,5)
    assert_equal '⑨ × 2',freeze(a,1,2,6)
    assert_equal '⑨ × 1',freeze(a,8,7)
    # Wynik bez przeżytej lekcji nie liczy się wcale.
    b.script("send_data('op'=>'score','score'=>60)")
    walk(500)
    assert_equal '…',parts(b,'#rack p').first.text_content
    walk(85_000)
    assert_equal ['dom','⑨ × 1'],[parts(b,'#rack p'),parts(b,'#rack small')].map { |list| list.first.text_content }
    assert_match(/żab: 7/,b.document.get_element_by_id('frogs').text_content)
    assert_empty messages.select { |m| m[:level] == 'error' }
  end
  def test_drobiazgi_zostaja_w_lodzie
    a = visit(@tab,JEZIORO)
    b = visit(guest('pc7').last,JEZIORO)
    words = ->(view) { parts(view,'#gifts small').map(&:text_content) }
    a.script("send_data('op'=>'gift','kind'=>'guzik','word'=>'  od   płaszcza babci ')")
    a.script("send_data('op'=>'gift','kind'=>'guzik','word'=>'drugi')")
    b.script("send_data('op'=>'gift','kind'=>'czołg','word'=>'nie')")
    b.script("send_data('op'=>'gift','kind'=>nil,'word'=>['x'])")
    walk(500)
    assert_equal ['kum','lewa','na szczęście','od płaszcza ba'],words[b]
    20.times do |i|
      walk(9100)
      a.script("send_data('op'=>'gift','kind'=>'moneta','word'=>'#{i}')")
    end
    walk(500)
    assert_equal (2..19).map(&:to_s),words[b]
    assert_equal words[a],words[visit(guest('pc7').last,JEZIORO)]
  end
end
