taps = local_storage.fetch('taps',0)
echo = document.get_element_by_id('echo')
on_message do |message|
  unless message.is_a?(Hash) && message['note']
    echo.text_content = message.to_s
    next
  end
  note = message['note']
  # Każdy głos ma własny początek obwiedni el.age().
  voice = echo.clone_node
  echo.replace_with(voice)
  echo = voice
  echo.text_content = message['text']
  echo.set_attribute('instrument',note[2])
  echo.set_attribute('pitch',note[3])
  echo.set_attribute('gain',note[4])
  echo.notes(nil,[note],title: message['text'])
end
