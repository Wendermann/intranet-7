class SymulacjaTest
  def test_glosy_w_dwoch_kartach
    one = open_page
    two = second_tab
    messages
    pitches = []
    instruments = []
    beat = nil
    8.times do
      one.document.query_selector('#stuk').click
      @clock.advance(300)
      sounds = messages.select { |m| m[:t] == 'notes' }
      beat ||= sounds.find { |m| m[:title].start_with?('Takt') }
      echoes = sounds.select { |m| m[:title].start_with?('Echo') }
      assert_equal [@tab,two].map { |t| t.state[:id] },echoes.map { |m| m[:tab] }.sort
      assert_equal echoes.first[:notes],echoes.last[:notes]
      note = echoes.first[:notes].first
      pitches << note[3]
      instruments << note[2]
    end
    assert_equal [60,62,64,65,67,69,71,60],pitches
    assert_equal %w[flet harfa],instruments.uniq
    assert_equal 'kotly',beat[:notes][0][2]
    assert_operator beat[:notes][0][4],:<,0.25
    [one,two.view].each do |v|
      node = v.document.get_element_by_id('echo')
      assert_operator node['gain'].to_f,:>,0
      assert_operator node['pitch'].to_i,:>,0
    end
  end

  def test_powrot_do_rozwiazanego_skrotu
    @clock.advance(300)
    @tab.switch('pc10')
    @tab.navigate('> proba me')
    question = messages.find { |m| m[:t] == 'ask' }
    assert_equal 'me',question[:word]
    @client.handle(t: 'answer',id: question[:id],value: true)
    @clock.advance(900)
    target = @tab.state[:target]
    assert_equal ['pc6/proba','proba'],target
    @tab.navigate('wyszukiwanie')
    @tab.go(-1)
    @clock.advance(900)
    assert_equal URL,@tab.view.location.href
    @tab.go(-1)
    %w[forward reload restore].each do |action|
      @tab.command(t: action,url: URL,target:)
      @clock.advance(900)
      refute messages.any? { |m| m[:t] == 'ask' }
      assert_equal '> proba me',@tab.state[:display]
      assert_equal URL,@tab.view.location.href
    end
    @tab.navigate(URL)
    assert_equal 'izbi',messages.find { |m| m[:t] == 'ask' }[:word]
  end

  def test_odswiezenie_plikow_przy_drugiej_karcie
    Dir.chdir(@dir) do
      base = 'strony/proba'
      FileUtils.mkdir_p(base)
      write = lambda do |version|
        File.write("#{base}/site.yaml",<<~YAML)
          pages:
            - {word: proba, title: T#{version}, file: p.yaml, scripts: [p.rb], styles: [p.rs],
               preamble: intro.yaml, preamble_style: intro.rs}
        YAML
        File.write("#{base}/p.yaml","--- {tag: p, text: W#{version}}")
        File.write("#{base}/p.rb","on_message { |m| document.title += 'S#{version}' + m }")
        File.write("#{base}/p.rs","// styl #{version}")
        File.write("#{base}/intro.yaml","--- {tag: p, text: P#{version}}")
        File.write("#{base}/intro.rs","// wstęp #{version}")
        File.write("#{base}/server.rb","on_open { |c| c.send_data('B#{version}') }")
      end
      write.call(1)
      @core.edit(t: 'service_grant',id: 'pc6',index: 0,grant: '3:0')
      open_page
      two = second_tab
      assert_equal 'T1S1B1',@tab.state[:title]
      messages
      write.call(2)
      @tab.command(t: 'reload')
      assert_equal '// wstęp 1',previews.first[:source]
      first_document
      fresh = previews.first
      assert_equal 'replaced',fresh[:comparison]
      assert_equal '// wstęp 2',fresh[:source]
      assert_includes fresh[:root].to_s,'P2'
      @clock.advance(900)
      assert_equal 'T2S2B2',@tab.state[:title]
      assert_equal 'W2',@tab.view.document.body.text_content
      assert_equal '// styl 2',messages.find { |m| m[:t] == 'style' }[:source]
      assert_equal 'T1S1B1S1B2',two.state[:title]
      assert_equal 1,@core.servers.size
    end
  end
end
