# Opiekun kapliczki: pamięta dziewiątki, żaby i drobiazgi w lodzie dla wszystkich urządzeń.
require 'json'
TUNE = JSON.parse(File.read('strony/cirno/melodyjka.json')).first
SLOTS = 18
KINDS = %w[zaba skarpeta moneta lodka kluczyk zoladz grzebien swieczka guzik]
FIRST = [['zaba','kum','ropucha'],['skarpeta','lewa','bałwan'],['moneta','na szczęście','opiekun jeziora']]
LESSON = 81_000

storage['gifts'] ||= FIRST.map { |kind,word,name| {'kind'=>kind,'word'=>word,'name'=>name,'at'=>Time.now.to_i} }
storage['best'] ||= {}
storage['frogs'] ||= 0
@guests = {}
@serial = 0

def crowd = broadcast('op'=>'crowd','list'=>@guests.map { |client,g| {'id'=>g[:id],'name'=>client.name} }.last(7))
def best = {'op'=>'best','list'=>storage['best'].values.max_by(9) { |b| [b['score'],-b['at']] }}
def gifts = {'op'=>'gifts','list'=>storage['gifts']}
def frogs = {'op'=>'frogs','count'=>storage['frogs']}
def now = performance.now

on_open do |client|
  @guests[client] = {id: @serial += 1}
  [best,gifts,frogs].each { |m| client.send_data(m) }
  TUNE['notes'].each { |notes| client.send_data('op'=>'tune','notes'=>notes) }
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
  when 'lesson' then guest[:since] = now
  when 'score'
    # Wynik liczy się tylko po całej lekcji i tylko raz.
    next unless guest[:since] && now-guest[:since] > LESSON-3000
    guest[:since] = nil
    score = data['score'].to_i.clamp(0,63)
    old = storage['best'][client.device]
    next if score.zero? || (old && old['score'] >= score)
    storage['best'][client.device] = {'name'=>client.name,'score'=>score,'at'=>Time.now.to_i}
    broadcast(best)
  when 'frogs'
    storage['frogs'] += data['count'].to_i.clamp(0,30)
    broadcast(frogs)
  when 'gift'
    word = data['word'].to_s.gsub(/\s+/,' ').strip[0,14]
    next unless KINDS.include?(data['kind']) && !word.empty?
    if guest[:gift] && now-guest[:gift] < 9000
      client.send_data('op'=>'wait')
      next
    end
    guest[:gift] = now
    storage['gifts'] = (storage['gifts']+[{'kind'=>data['kind'],'word'=>word,'name'=>client.name,'at'=>Time.now.to_i}]).last(SLOTS)
    broadcast(gifts)
  end
end
