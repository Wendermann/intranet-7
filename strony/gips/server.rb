LIMIT_TEXT = 98
LIMIT_NAME = 21
KEEP = 343
CHUNK = 2
LOADS = 7
GAP = 7000
SEED = [
  {'seq'=>1,'name'=>'Dyżurna','text'=>'Gips trzyma. Skrętka pękła w trzech miejscach.','ink'=>0,'device'=>'seed'},
  {'seq'=>2,'name'=>'Monter','text'=>'Składałem to na ślinę i taśmę. Niech poleży.','ink'=>1,'device'=>'seed'},
  {'seq'=>3,'name'=>'Nocna zmiana','text'=>'RSA-3 nic tu nie da, tekst i tak wychodzi ten sam.','ink'=>2,'device'=>'seed'},
  {'seq'=>4,'name'=>'Z ósemki','text'=>'Ósemka nie istnieje, a router i tak się przewrócił.','ink'=>3,'device'=>'seed'},
  {'seq'=>5,'name'=>'Praktykant','text'=>'Pożyczyłem śrubokręt. Checker kazał oddać.','ink'=>0,'device'=>'seed'},
  {'seq'=>6,'name'=>'Dozór','text'=>'Preambuła: najpierw zdjęcie, potem życzenia.','ink'=>1,'device'=>'seed'},
  {'seq'=>7,'name'=>'Wnuczka','text'=>'Dziadku, nie wstawaj, septety same się ułożą.','ink'=>2,'device'=>'seed'},
  {'seq'=>8,'name'=>'Listonosz','text'=>'Pozdrowienia i jeden pakiet bez ACK.','ink'=>3,'device'=>'seed'},
  {'seq'=>9,'name'=>'Od kabli','text'=>'Trzy pęknięcia, trzy opaski. Liczę do szóstki.','ink'=>0,'device'=>'seed'},
  {'seq'=>10,'name'=>'Sąsiad','text'=>'U mnie tylko zwichnięty wentylator.','ink'=>1,'device'=>'seed'},
  {'seq'=>11,'name'=>'Archiwum','text'=>'Zapisuję każdy podpis, nawet krótki jak bit.','ink'=>2,'device'=>'seed'},
  {'seq'=>12,'name'=>'Z poczekalni','text'=>'Czekam na marker. Gips jest wspólny.','ink'=>3,'device'=>'seed'}
]
storage['entries'] ||= SEED.map(&:dup)
storage['seq'] ||= storage['entries'].map { |e| e['seq'].to_i }.max.to_i
@pace = {}
@here = []

def roster
  @here.map { |c| {'device'=>c.device,'name'=>c.name} }.uniq { |r| r['device'] }
end

# Historia idzie po kilka podpisów, każda porcja w osobnym przebiegu: długiego listu
# zajęty komputer nie zdążyłby zaszyfrować w czasie jednego skryptu.
def feed(client, op, before = nil, left = LOADS, extra = {})
  list = storage['entries']
  list = list.select { |e| e['seq'] < before } if before
  page = list.last(CHUNK)
  more = list.size > page.size
  left = more ? left-1 : 0
  client.send_data(extra.merge('op'=>op,'entries'=>page,'more'=>more,'left'=>left))
  set_timeout(90) { feed(client,'older',page[0]['seq'],left) if @here.include?(client) } if left > 0
end

def tell_all(payload)
  broadcast(payload.merge('here'=>roster,'total'=>storage['entries'].size))
end

on_open do |client|
  @here << client
  feed(client,'hello',nil,LOADS,'you'=>client.name)
  set_timeout(1) { tell_all('op'=>'here') }
end

on_close do |client|
  @here.delete(client)
  tell_all('op'=>'here') unless @here.empty?
end

on_message do |client, data|
  next unless data.is_a?(Hash)
  case data['op']
  when 'older'
    feed(client,'older',data['before'].to_i)
  when 'sign'
    now = performance.now
    last = @pace[client.device]
    if last && now-last < GAP
      client.send_data('op'=>'deny','why'=>'Marker jeszcze schnie. Odczekaj siedem sekund.')
      next
    end
    name = data['name'].to_s.strip[0,LIMIT_NAME]
    text = data['text'].to_s.strip[0,LIMIT_TEXT]
    if name.empty? || text.empty?
      client.send_data('op'=>'deny','why'=>'Potrzebny podpis i choć jedno słowo na gipsie.')
      next
    end
    ink = data['ink'].to_i % 4
    storage['seq'] += 1
    entry = {'seq'=>storage['seq'],'name'=>name,'text'=>text,'ink'=>ink,
             'device'=>client.device,'from'=>client.name}
    storage['entries'] << entry
    storage['entries'].shift while storage['entries'].size > KEEP
    @pace[client.device] = now
    tell_all('op'=>'add','entry'=>entry)
  end
end
