@die = Exe.instantiate_streaming('stempel.exe')
@papers = document.get_element_by_id('papers').children
@form,@seal,@next = %w[docket seal next].map { |id| document.get_element_by_id(id) }
@at = @score = 0

def feed
  @stamped = false
  @sheet = @papers[@at]
  %w[topic parcel order check].each { |key| @form[key] = @sheet[key] }
  @form['serial'] = "0#{@at+1}  /  07"
  @form['index'] = @at
  @form['score'] = "#{@score} / 7"
  @form['best'] = "Rekord   #{local_storage.fetch('best',0)} / 7"
  @form['result'] = 0
  @seal['visible'] = 0
  @next['caption'] = @at == @papers.size-1 ? 'Nowa zmiana' : 'Następna przesyłka'
end

def stamp(choice)
  return if @stamped
  @stamped = true
  right = choice == @sheet['accept']
  @score += 1 if right
  @seal.canvas.palette = choice == 1 ? %w[none #1b6d59 #1b6d59 #197357 #348765 #207760 #136349] :
                                      %w[none #9c362f #ba422c #943125 #b94235 #a23531 #9e291c]
  @die.memory.pixels(@die.exports.stamp(@at,choice),@seal.canvas)
  @seal['visible'] = 1
  @form['result'] = right ? 1 : -1
  @form['score'] = "#{@score} / 7"
  @form['why'] = @sheet['why']
  if @at == @papers.size-1
    local_storage['best'] = [local_storage.fetch('best',0),@score].max
    @form['best'] = "Rekord   #{local_storage['best']} / 7"
  end
  @seal.notes(nil,[[0,0.12,'wiolonczele_pizz',right ? 55 : 38,0.65]])
end

def advance
  return unless @stamped
  @at = (@at+1) % @papers.size
  @score = 0 if @at.zero?
  feed
end
document.get_element_by_id('hold').on_click { stamp(0) }
document.get_element_by_id('pass').on_click { stamp(1) }
@next.on_click { advance }
document.add_event_listener('keydown') do |e|
  case e.key
  when 'Left' then stamp(0)
  when 'Right' then stamp(1)
  when 'Enter' then advance
  end
end
feed
