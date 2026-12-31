storage['yank'] ||= 0
on_open do |client|
  client.send_data('op' => 'hello', 'yank' => storage['yank'])
end
on_message do |client, data|
  op = data.is_a?(Hash) ? (data['op'] || data[:op]) : data
  next unless op.to_s == 'yank'
  storage['yank'] = storage['yank'].to_i + 1
  broadcast('op' => 'yank', 'yank' => storage['yank'], 'from' => client.name)
end
beat = 0
set_interval(1600) do
  beat += 1
  broadcast('op' => 'tick', 'tick' => beat, 'yank' => storage['yank'])
end
