slug = document.get_element_by_id('slug')
hint = document.get_element_by_id('hint')
mark = document.get_element_by_id('mark')
kind = mark['kind'].to_s

on_message do |msg|
  next unless msg.is_a?(Hash) && msg['op'] == 'tick'
  n = msg['tick'].to_i
  if kind == 'nbsp'
    hint.text_content = n.even? ? 'Wysuń nit w prawo. Szczelina zostaje twarda.' : 'Drugi bliźniak ma dłuższą szparę.'
  else
    hint.text_content = n.even? ? 'Pociągnij składkę w górę. Szpara zostaje długa.' : 'Drugi bliźniak ma węższy nit.'
  end
end

slug.add_event_listener('pull') do |event|
  dx = event.detail[:dx].to_f
  dy = event.detail[:dy].to_f
  moved = kind == 'nbsp' ? dx > 30 : dy < 0-30
  next unless moved
  slug['out'] = 1
  mark['show'] = 1
  send_data('op' => 'yank')
  hint.text_content = kind == 'nbsp' ? 'U+00A0 nie dzieli adresu. To jeden wyraz.' : 'U+2003 też nie dzieli. Inny bliźniak, inna strona.'
end
