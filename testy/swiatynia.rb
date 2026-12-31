# Pełny spacer z klawiaturą i myszą, przez tę samą granicę co okno.
class SymulacjaTest
  SWIATYNIA = '> świątynia echo izbi'
  def zwiedzaj(view,key,down = true)
    view.command(t: 'event',type: down ? 'keydown' : 'keyup',detail: {key:})
  end

  def test_swiatynia_siedem_inskrypcji_i_powrot
    view = visit(@tab,SWIATYNIA)
    eye = view.document.get_element_by_id('eye')
    sign = view.document.get_element_by_id('inscription')
    output = messages
    assert output.any? { |m| m[:t] == 'doc' && m[:head].include?('program: krok.exe') }
    assert output.any? { |m| m[:t] == 'notes' && m[:notes].any? { |n| n[2] == 'rog' } }
    %w[flame rune].each do |id|
      uid = view.document.get_element_by_id(id).uid
      frames = output.select { |m| m[:t] == 'frame' && m[:node] == uid }
      assert_operator frames.map { |m| m[:px] }.uniq.size,:>,2
    end
    refute output.any? { |m| m[:level] == 'error' }
    zwiedzaj(view,'E')
    zwiedzaj(view,'E',false)
    assert_equal 0,eye['realm']
    zwiedzaj(view,'W')
    lines = []
    110.times do
      walk(100)
      lines << sign['line'] if sign['near'].to_i >= 0
    end
    assert_equal 8,lines.uniq.size
    assert_includes lines.last,'Router-Strażnik'
    assert_in_delta eye['gate']-eye['gate_depth']/2-0.3,eye['z'],0.25
    zwiedzaj(view,'W',false)
    [1,0].each do |realm|
      zwiedzaj(view,'E')
      zwiedzaj(view,'E',false)
      walk(200)
      assert_equal realm,eye['realm']
      assert_in_delta 0,eye['z'],0.01
      next if realm.zero?
      zwiedzaj(view,'W')
      walk(11_000)
      zwiedzaj(view,'W',false)
      assert_includes sign['line'],'Ósemka'
    end
    assert_empty messages.select { |m| m[:level] == 'error' }
  end

  def test_swiatynia_obrot_ruch_i_pauza
    view = visit(@tab,SWIATYNIA)
    eye = view.document.get_element_by_id('eye')
    view.command(t: 'event',type: 'click',node: eye.uid)
    assert_same eye,view.document.pointer_lock_element
    view.command(t: 'event',type: 'mousemove',node: eye.uid,detail: {dx: 80,dy: -35})
    zwiedzaj(view,'W')
    zwiedzaj(view,'A')
    walk(550)
    assert_operator eye['yaw'],:>,0
    assert_operator eye['pitch'],:>,0
    assert_operator eye['z'],:>,1
    assert_operator eye['x'],:<,-0.5
    @client.handle(t: 'visibility',on: false)
    assert_nil view.document.pointer_lock_element
    messages
    position = eye.attributes.dup
    walk(4500)
    assert_equal position,eye.attributes
    assert_empty messages.map { |m| m[:t] } & %w[notes frame patch]
    @client.handle(t: 'visibility',on: true)
    walk(700)
    assert_in_delta position['z'],eye['z'],0.35
    assert_empty messages.select { |m| m[:level] == 'error' }
  end

  def test_swiatynia_zjawa_przychodzi_strumieniem
    a = visit(@tab,SWIATYNIA)
    other,tab = guest('pc7')
    b = visit(tab,SWIATYNIA)
    shade = parts(b,'#shades i').first
    refute_nil shade
    assert_equal 'dom',shade['name']
    zwiedzaj(a,'W')
    walk(1100)
    zwiedzaj(a,'W',false)
    walk(900)
    assert_operator shade['z'],:>,3
    assert_in_delta a.document.get_element_by_id('eye')['z'],shade['z'],0.08
    zwiedzaj(a,'W')
    walk(9500)
    zwiedzaj(a,'E')
    walk(800)
    assert_equal 0,shade['visible']
    @tab.close
    walk(800)
    assert_empty parts(b,'#shades i')
    assert_empty messages.select { |m| m[:level] == 'error' }
    refute_includes other.out,'"level":"error"'
  end
end

class SymulacjaTest
  def test_szybkie_atrybuty_bez_pelnego_drzewa
    v = open_page
    root = v.document.body
    @tab.flush(1.0)
    rev = messages.last[:rev]
    60.times do |i|
      root.patch(x: -1)
      root.patch(x: i, label: "kadr #{i}")
      @tab.flush(1+(i+1)/60.0)
    end
    frames = messages
    assert_equal 60,frames.size
    frames.each_with_index do |m,i|
      assert_equal ['patch',rev,[[root.uid,{x: i,label: "kadr #{i}"}]]],m.values_at(:t,:rev,:changes)
    end
    @tab.hidden = true
    root.patch(x: 999)
    @tab.flush(3)
    assert_empty messages
    @tab.hidden = false
    @tab.flush(4)
    latest = messages.last
    assert_equal 'dom',latest[:t]
    assert_equal 999,latest[:root][:a][:x]
    assert_equal rev+1,latest[:rev]
  end

  def test_blokada_kursora_wymaga_klikniecia
    v = open_page
    button = v.document.get_element_by_id('stuk')
    button.request_pointer_lock
    assert_nil v.document.pointer_lock_element
    button.on_click { button.request_pointer_lock }
    v.command(t: 'event',node: button.uid,type: 'click')
    assert_equal button.uid,messages.find { |m| m[:t] == 'pointer_lock' }[:node]
    button.remove
    assert_nil v.document.pointer_lock_element
    assert_nil messages.find { |m| m[:t] == 'pointer_lock' }.fetch(:node)
  end
end
