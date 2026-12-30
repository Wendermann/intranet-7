storage['total'] ||= 0
on_message do |client,data|
  if data == 'stuk'
    storage['total'] += 1
    broadcast("Echo: #{storage['total']}")
  end
end
beat = 0
set_interval(1500) do
  beat += 1
  broadcast("Takt #{beat}, razem: #{storage['total']}")
end
