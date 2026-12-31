# Kapelmistrz: jedno wykonanie dla wszystkich. Strojenie, trzy części, owacja i dzień przerwy,
# potem znów od nowa. Nuty wychodzą porcjami tylko chwilę naprzód, wstecz nie ma niczego.
require 'json'
PART = 2000
AHEAD = 4500
LEAD = 7000
REST = [0,6000,2000,1500,48_000]
SCORE = JSON.parse(File.read('strony/koncert/nuty.json'))
HOUSES = %w[sołtys młyn gajówka]

# Zegar koncertu liczy od strojenia. Pierwszy gość trafia jeszcze na koniec przerwy.
@start = (performance.origin+performance.now).round+LEAD
def now = performance.origin+performance.now-@start
@parts = []
@bill = []
SCORE.each_with_index do |piece,i|
  # Każda część wchodzi na początku porcji, więc cisza przed nią dopełnia się do pełnych dwóch sekund.
  at,bars,long = @parts.size*PART,0,(piece['length']*1000).round
  piece['sections'].each do |s|
    @bill << {'at'=>(at+s['at']*1000).round,'long'=>(s['long']*1000).round,'piece'=>i,'title'=>piece['title'],'label'=>s['label'],'sky'=>s['sky'],'bars'=>s['bars'],'from'=>bars}.compact
    bars += s['bars']
  end
  @parts.concat(piece['notes'])
  @parts.concat([[]]*((long+REST[i])/PART.to_f-piece['notes'].size).ceil.clamp(0,99))
  rest = @parts.size*PART-at-long
  @bill << {'at'=>at+long,'long'=>rest,'piece'=>i,'title'=>i < 4 ? 'Cisza' : 'Przerwa','label'=>['Kapelmistrz podnosi patyk','Między częściami się nie klaszcze. Krowa kaszle','Ktoś przełknął za dużo trawy','Wiatr składa nuty',''][i],'sky'=>'rest'}
end
LOOP = @parts.size*PART

@guests = {}
@serial = 0
def crowd
  list = HOUSES.each_with_index.map { |name,i| {'id'=>-1-i,'name'=>name} }+@guests.map { |client,g| {'id'=>g[:id],'name'=>client.name} }
  broadcast('op'=>'crowd','list'=>list.last(7))
end

on_open do |client|
  @guests[client] = {id: @serial += 1,next: nil}
  client.send_data('op'=>'hello','start'=>@start,'loop'=>LOOP,'id'=>@serial,'show'=>storage.fetch('shows',0))
  @bill.each_slice(16) { |list| client.send_data('op'=>'bill','list'=>list) }
  crowd
end
on_close do |client|
  @guests.delete(client)
  crowd
end
on_message do |client,data|
  guest = @guests[client]
  next unless guest && data.is_a?(Hash)
  case data['op']
  when 'watch'
    guest[:next] = data['on'] ? (now/PART).floor : nil
  when 'blink'
    next if now-(guest[:blink] || -9999) < 160
    guest[:blink] = now
    broadcast('op'=>'blink','id'=>guest[:id])
  end
end

set_interval(150) do
  @guests.each do |client,guest|
    index = guest[:next] or next
    next if index*PART > now+AHEAD
    guest[:next] = index+1
    notes = @parts[index % @parts.size]
    client.send_data('op'=>'part','at'=>index*PART,'notes'=>notes) unless notes.empty?
  end
  if @lap != now.div(LOOP)
    storage['shows'] = storage.fetch('shows',0)+1 if @lap
    @lap = now.div(LOOP)
    broadcast('op'=>'show','show'=>storage.fetch('shows',0))
  end
end
