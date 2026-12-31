class SymulacjaTest
  CENTRUM = '> centrum stacja lab'
  def test_odprawa_i_pamiec_rekordu
    v = visit(@tab,CENTRUM)
    node = ->(id) { v.document.get_element_by_id(id) }
    form = node['docket']
    assert messages.any? { |m| m[:t] == 'doc' && m[:head].include?('program: stempel.exe') }
    assert_equal 0,form['index']
    node['next'].click
    assert_equal 0,form['index']
    %w[pass hold hold hold pass hold pass].each_with_index do |choice,i|
      assert_equal i,form['index']
      node[choice].click
      node[choice].click
      assert_equal 1,form['result']
      assert_equal "#{i+1} / 7",form['score']
      refute_empty form['why']
      output = messages
      refute output.any? { |m| m[:level] == 'error' }
      frames = output.select { |m| m[:t] == 'frame' }
      assert_equal 1,frames.size
      assert_operator frames.first[:px].chars.uniq.size,:>,2
      node['next'].click
    end
    assert_equal 0,form['index']
    assert_equal '0 / 7',form['score']
    node['hold'].click
    assert_equal(-1,form['result'])
    assert_equal '0 / 7',form['score']
    assert_equal 'Rekord   7 / 7',visit(@tab,CENTRUM).document.get_element_by_id('docket')['best']
  end

  def test_skok_z_programu
    v = visit(@tab,JEZIORO)
    assert messages.any? { |m| m[:t] == 'doc' && m[:head].include?('program: skok.exe') }
    [0.0,0.5,1.0].each do |q|
      x,y = v.script("spot({from: [-18,20],to: [22,30],high: 120},#{q})")
      assert_in_delta(-18+40*q,x,0.001)
      assert_in_delta 20+10*q-480*q*(1-q),y,0.001
    end
  end
end
