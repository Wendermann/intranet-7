class SymulacjaTest
  def result = messages.select { |m| m[:t] == 'search' }.last

  def test_trzy_dlugosci
    @clock.advance(300)
    @tab.switch('pc6')
    @clock.mode = 'sim'
    view = open_page('> proba')
    assert_empty @net.pdus
    assert_equal URL,view.location.href
    link = view.document.create_element('a')
    link.href = '> proba'
    assert_equal URL,link.href
    assert_equal URL,@tab.urls.last
    assert_equal '> proba',@tab.state[:display]
    @client.handle(t: 'favorite',url: '> proba',title: 'Głos',on: true)
    assert_equal URL,@core.store.data['favorites'].last['url']
    @tab.switch('pc1')
    @clock.advance(900)
    assert_equal URL,@tab.state[:display]
    assert_equal URL,@tab.view.location.href
    @tab.navigate('> proba me')
    @clock.advance(300)
    question = messages.find { |m| m[:t] == 'ask' }
    @client.handle(t: 'answer',id: question[:id],value: true)
    assert_equal 'error',@tab.state[:state]
    @tab.switch('pc10')
    @tab.navigate('> proba me')
    question = messages.select { |m| m[:t] == 'ask' }.last
    assert_equal 'me',question[:word]
    @client.handle(t: 'answer',id: question[:id],value: true)
    @clock.advance(900)
    assert_equal URL,@tab.view.location.href
    assert_equal '> proba me',@tab.state[:display]
    assert_equal URL,@core.store.data['history'].first['url']
    @tab.switch('pc6')
    @clock.advance(100)
    assert_equal '> proba',@tab.state[:display]
  end

  def test_zasieg
    @core.edit(t: 'service_add',id: 'pc2',dir: 'proba')
    %w[pc1 pc10].each { |id| @core.edit(t: 'configure',id:,policy: 'all') }
    @clock.advance(300)
    assert_equal '> proba me pl',open_page('> proba me').location.href
    @tab.switch('pc10')
    assert_equal URL,open_page('> proba me').location.href
    assert_equal URL,open_page('> proba me izbi').location.href
  end

  def test_konflikt_w_podsieci
    @core.edit(t: 'add',kind: 'pc')
    @core.edit(t: 'configure',id: 'pc9',name: 'me')
    @core.edit(t: 'connect',a: 'r3',b: 'pc9')
    @clock.advance(300)
    @tab.switch('pc10')
    choices = @net.nodes['pc10'][:names].select { |n| n[:word] == 'me' }
    assert_equal 2,choices.size
    real,other = choices.sort_by { |n| n[:from] }
    @core.decision(@net.nodes['pc10'],other,'accepted')
    @tab.navigate('> proba me')
    assert_equal 'Brak strony',@tab.state[:status]
    @core.decision(@net.nodes['pc10'],real,'accepted')
    assert_equal 'rejected',other[:state]
    assert_equal URL,open_page('> proba me').location.href
    refute messages.any? { |m| m[:t] == 'ask' }
  end

  def test_zdalne_wyniki
    @clock.mode = 'sim'
    @clock.advance(300)
    assert @net.pdus.values.any? { |p| p[:title] == 'NAZWA' && p[:plain].include?('Wspólny licznik') }
    @tab.navigate('PROBA')
    first = result
    assert_empty first[:results]
    assert_includes first[:pending],'izbi'
    @clock.advance(600)
    last = result
    assert_empty last[:pending]
    assert_equal [URL,'> ⑦ me izbi'],last[:results].map { |r| r[:url] }
    assert_equal 'izbi',last[:results].first[:source]
    assert @net.pdus.values.any? { |p| p[:title] == 'PYTANIE' && p[:plain].include?('results') && p[:layers][2][:fields].to_h['Skoki'].to_i >= 3 }
    @tab.navigate('licznik glosow')
    @clock.advance(600)
    assert_equal [URL],result[:results].map { |r| r[:url] }
    @tab.navigate('PROBA')
    @tab.navigate('xyz')
    @clock.advance(600)
    assert_empty result[:results]
  end

  def test_lokalne_wyniki_i_podpowiedzi
    @clock.advance(300)
    @tab.switch('pc10')
    @tab.navigate('próba')
    assert_equal 'Twoja podsieć',result[:results].first[:source]
    @client.handle(t: 'suggest',query: 'PROBA')
    assert_equal URL,messages.last[:results].first[:url]
    @core.edit(t: 'name_decision',id: 'pc10',word: 'me',address: @net.nodes['pc6'][:address],state: 'rejected')
    assert_empty result[:results]
    @tab.navigate('> proba me')
    assert_equal 'Nazwa odrzucona',@tab.state[:status]
    @client.handle(t: 'favorite',url: '> kot a pl',title: 'Kot',on: true)
    @client.handle(t: 'suggest',query: 'kot')
    assert_equal 'Zakładki',messages.last[:results].first[:source]
    @tab.switch('pc1')
    open_page
    @client.handle(t: 'suggest',query: 'glosu')
    assert_equal 'Historia',messages.last[:results].first[:source]
  end
end
