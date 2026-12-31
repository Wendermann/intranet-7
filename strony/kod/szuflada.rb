drawer = document.get_element_by_id('drawer')
hint = document.get_element_by_id('hint')
stamp = document.get_element_by_id('stamp')

on_message do |msg|
  next unless msg.is_a?(Hash) && msg['op'] == 'tick'
  stamp.text_content = msg['tick'].to_i.even? ? 'ZOSTAŁO' : 'NIC NIE SPADŁO'
end

drawer.add_event_listener('pull') do |event|
  dy = event.detail[:dy].to_f
  if dy > 40
    drawer['open'] = 1
    hint.text_content = 'Twarda spacja skleiła DROP z TABLE. Szuflada stoi.'
    send_data('op' => 'yank')
  elsif dy < 0-30
    drawer['open'] = 0
    hint.text_content = 'Wsuń albo wysuń. Nic się nie kasuje.'
  end
end
