Exe.instantiate_streaming('glos.exe',octave: ->(step) { 60 + [0,2,4,5,7,9,11][step] }) do |instance|
  screen = document.create_element('canvas')
  screen['w'],screen['h'],screen['scale'] = 48,9,2
  label = document.create_element('small')
  label.text_content = 'glos.exe'
  echo.before(screen,label)
  scope = screen.canvas
  scope.palette = %w[#142844 #142844 #3a5b73 #285066 #62e1cc #ffb761 #62e1cc]
  document.body.add_event_listener('click') do |event|
    next unless event.target == document.get_element_by_id('stuk')
    note = instance.exports.pitch(taps-1)
    label.text_content = "EXE · MIDI #{note}"
    instance.memory.pixels(instance.exports.draw(note),scope)
  end
end
