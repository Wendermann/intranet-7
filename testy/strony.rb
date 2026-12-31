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

  # Strona z historią `list` pod kluczem `key`; usługa startuje, gdy ktoś na nią wejdzie.
  def page_with(url,device,key,list)
    allow(device)
    @tab.switch(device)
    @core.store.data['services']["#{device}/#{url}"] = {key=>list,'seq'=>list.size,'greeted'=>{device=>true}}
    view = open_page(url == 'gips' ? '> gips' : '> podwórko')
    @clock.advance(3_000)
    view
  end

  WORDS = %w[septet Żarówka kompot preambuła i gołąb wycieraczka śrubokręt nie].freeze
  def history(count)
    (1..count).map do |i|
      text = case i % 7
             when 0 then '!'
             when 1 then 'W'*98
             when 2 then WORDS.cycle.take(14).join(' ')[0,98]
             else WORDS.rotate(i).take(1+i%5).join(' ')
             end
      {'seq'=>i,'name'=>i%5 == 0 ? 'W'*21 : 'Dozór','who'=>i%5 == 0 ? 'W'*18 : 'dom','text'=>text,'ink'=>i%4,
       'device'=>'pc8','bot'=>i%3 == 0 ? 1 : nil}.compact
    end
  end

  def numbers(node,*keys) = keys.map { |k| node[k].to_f }

  def rope(count)
    view = page_with('podworko','pc11','log',history(count))
    yard = view.document.get_element_by_id('yard')
    line = view.document.get_element_by_id('line')
    drag = lambda do |detail|
      view.command(t: 'event',node: yard.uid,type: 'pull',detail:)
      @clock.advance(400)
    end
    seen = {}
    check = lambda do
      cards = line.children.map { |c| [*numbers(c,'at','wide'),c['who'].to_i > 3 ? 44 : 0,c['seq'].to_i] }
      cards.combination(2) do |a,b|
        next if (a[0]-b[0]).abs > 700
        assert_operator (a[0]-b[0]).abs,:>=,(a[1]+a[2]+b[1]+b[2])/2.0,"kartki #{a.last} i #{b.last}"
      end
      cards.each do |at,_,_,seq|
        assert_equal seen[seq],at,"kartka #{seq} zmieniła miejsce" if seen[seq]
        seen[seq] = at
      end
    end
    check.call
    assert_equal 0,yard['climb'] % 1
    drag.({dx: 0,dy: 30,held: false})
    assert_equal(-1,yard['climb']-yard['along']/1130)
    drag.({dx: 0,dy: 47.5,held: true})
    assert_in_delta(-1-47.5/180,yard['climb']-yard['along']/1130,0.001)
    drag.({dx: 0,dy: 0,held: false})
    assert_equal 0,yard['climb'] % 1
    drag.({dx: 200,dy: 10,held: false})
    assert_equal 1130,yard['along']
    assert_equal 0,yard['climb'] % 1
    60.times { drag.({dx: 0,dy: 900,held: false}); check.call }
    assert_equal count,seen.size
    assert_in_delta 0,yard['older'],0.001
    drag.({dx: -9_000,dy: -90_000,held: false})
    assert_in_delta 0,yard['newer'],0.001
  end
  def test_podworko_uklad_calej_historii = rope(343)
  def test_podworko_uklad_krotkiej_historii = rope(24)

  # Obrócone ramki tekstu i podpisu z rozwiniętego gipsu: rogi i osie.
  def boxes(node)
    x,s,wide,high,long,mark,tilt,side,total = numbers(node,*%w[x s wide high long mark tilt side total])
    sin,cos = Math.sin(tilt),Math.cos(tilt)
    [[0,(high-total)/2,wide,high],[side,(total-mark)/2,long,mark]].map do |lx,ly,w,h|
      cx,cy = x+lx*cos-ly*sin,s+lx*sin+ly*cos
      corners = [[-1,-1],[1,-1],[1,1],[-1,1]].map { |a,b| [cx+a*w/2*cos-b*h/2*sin,cy+a*w/2*sin+b*h/2*cos] }
      [corners,[[cos,sin],[-sin,cos]]]
    end
  end

  def gap(a,b)
    (a[1]+b[1]).map do |ux,uy|
      one,two = [a,b].map { |q| q[0].map { |x,y| x*ux+y*uy } }
      [two.min-one.max,one.min-two.max].max
    end.max
  end

  def test_gips_podpisy_nie_nachodza
    view = page_with('gips','pc7','entries',history(343))
    cast = view.document.get_element_by_id('cast')
    seen = {}
    40.times do
      cast.children.each { |node| seen[node.uid] ||= [node['s'].to_f,boxes(node)] }
      view.command(t: 'event',node: cast.uid,type: 'pull',detail: {dx: 0,dy: 900,held: false})
      @clock.advance(1_500)
      break if seen.size == 343
    end
    assert_equal 343,seen.size
    near = seen.values.sort_by(&:first)
    near.each_with_index do |(s,mine),i|
      near[i+1..].each do |other,theirs|
        break if other-s > 420
        mine.product(theirs) { |a,b| assert_operator gap(a,b),:>,2 }
      end
      mine.each { |corners,_| corners.each { |x,_| assert_operator x.abs,:<=,236 } }
    end
  end
end
