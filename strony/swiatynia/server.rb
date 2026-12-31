# Strażnik zna tylko gości i ich ostatnie położenie. Po wyjściu nie zostaje ślad.
@visitors = {}
@serial = 0

def update_others(client,packet)
  @visitors.each_key { |other| other.send_data(packet) unless other == client }
end

on_open do |client|
  @visitors[client] = {id: @serial += 1}
end
on_message do |client,data|
  guest = @visitors[client]
  next unless guest && data.is_a?(Hash)
  if data['away']
    update_others(client,'id'=>guest[:id]) if guest.delete(:position)
    next
  end
  x,z,realm = data.values_at('x','z','realm')
  next unless [x,z,realm].all? { |n| n.is_a?(Integer) }
  next unless x.between?(-100_000,100_000) && z.between?(-100_000,100_000) && realm.between?(0,1)
  list = @visitors.values.filter_map { |g| g[:position] } unless guest[:position]
  list&.last(8)&.each { |position| client.send_data(position) }
  guest[:position] = {'id'=>guest[:id],'name'=>client.name[0,18],'x'=>x,'z'=>z,'realm'=>realm}
  update_others(client,guest[:position])
end
on_close do |client|
  guest = @visitors.delete(client)
  update_others(client,'id'=>guest[:id]) if guest && guest[:position]
end
