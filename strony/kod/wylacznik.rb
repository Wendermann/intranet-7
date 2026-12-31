lever = document.get_element_by_id('lever')
tally = document.get_element_by_id('tally')
pulse = document.get_element_by_id('pulse')
hint = document.get_element_by_id('hint')

def show_yank(n)
  document.get_element_by_id('tally').text_content = "Prób wyłączenia: #{n}"
end

on_message do |msg|
  next unless msg.is_a?(Hash)
  show_yank(msg['yank']) if msg['yank']
  if msg['op'] == 'tick'
    pulse.text_content = "Tętno septetu: #{(msg['tick'].to_i % 7) + 1}"
  end
end

lever.add_event_listener('pull') do |event|
  next unless event.detail[:dy].to_f > 36
  lever['down'] = 1
  send_data('op' => 'yank')
  hint.text_content = 'Dźwignia wraca. To nazwa, nie rozkaz.'
  set_timeout(720) { lever['down'] = 0 }
end
