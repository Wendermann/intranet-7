taps = local_storage.fetch('taps',0)
on_message do |message|
  document.get_element_by_id('echo').text_content = message
end
