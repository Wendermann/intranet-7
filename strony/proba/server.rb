storage['total'] ||= 0
scale = [60,62,64,65,67,69,71]
instruments = %w[flet harfa oboj skrzypce_spic]
on_message do |client,data|
  if data == 'stuk'
    i = storage['total']
    storage['total'] += 1
    instrument = instruments[(i / 4) % instruments.size]
    broadcast(text: "Echo: #{i+1}",note: [0,0.65,instrument,scale[i % 7],1])
  end
end
beat = 0
set_interval(1500) do
  beat += 1
  broadcast(text: "Takt #{beat}, razem: #{storage['total']}",note: [0,0.45,'kotly',48,0.16])
end
