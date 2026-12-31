cord = document.get_element_by_id('cord')
plaque = document.get_element_by_id('plaque')
punch = document.get_element_by_id('punch')
line = document.get_element_by_id('line')

def flip(on)
  document.get_element_by_id('plaque')['show'] = on
  document.get_element_by_id('punch')['show'] = on
  document.get_element_by_id('cord')['bow'] = on
end

on_message do |msg|
  next unless msg.is_a?(Hash) && msg['op'] == 'tick'
  n = msg['tick'].to_i
  line.text_content = n.even? ? 'Sznurek rusza ludkiem, nie oknem' : 'Listek próbuje krzyknąć co siódmy takt'
end

cord.add_event_listener('pull') do |event|
  next unless event.detail[:dy].to_f > 28
  flip(1)
  send_data('op' => 'yank')
  set_timeout(1600) { flip(0) }
end
