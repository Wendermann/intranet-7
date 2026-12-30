KEEP = 343
PAGE = 27
WAIT = 2800
COOL = 18_000
QUIET = 60_000
NAMES = ['Sąsiad z trzeciego','Dozorca','Inżynier z parteru','Ciotka z oficyny']
SEED = [
  {'seq'=>1,'who'=>'Dozorca','bot'=>1,'text'=>'Preambuła: brama zamknięta, podwórko otwarte.'},
  {'seq'=>2,'who'=>'Sąsiad z trzeciego','bot'=>0,'text'=>'Drabina znowu na mojej wycieraczce. Pożyczona.'},
  {'seq'=>3,'who'=>'Inżynier z parteru','bot'=>2,'text'=>'Latarnia mruga co 10, czyli 13 siódemkowo.'},
  {'seq'=>4,'who'=>'Ciotka z oficyny','bot'=>3,'text'=>'Szyfruję: na poczcie gipsują router.'}
]
storage['log'] ||= SEED.map(&:dup)
storage['seq'] ||= storage['log'].map { |m| m['seq'].to_i }.max.to_i
@cool = [-COOL]*4
@pending = false
@human = 0
@small = 0
@last = 0
@here = []
storage['greeted'] ||= {}

def folk
  @here.map { |c| {'device'=>c.device,'name'=>c.name} }.uniq { |r| r['device'] }
end

def page(before = nil)
  list = storage['log']
  list = list.select { |m| m['seq'] < before } if before
  chunk = list.last(PAGE)
  {'log'=>chunk,'more'=>list.size > chunk.size,'oldest'=>chunk.dig(0,'seq'),'folk'=>folk}
end

def push(who, text, bot = nil)
  storage['seq'] += 1
  msg = {'seq'=>storage['seq'],'who'=>who,'text'=>text.to_s[0,140]}
  msg['bot'] = bot if bot
  storage['log'] << msg
  storage['log'].shift while storage['log'].size > KEEP
  broadcast('op'=>'say','msg'=>msg,'folk'=>folk)
  msg
end

def seven(text)
  text.gsub(/\d+/) { |n| "#{n} (#{n.to_i.to_s(7)}₇)" }
end

def pick_bot(text)
  t = text.downcase
  return 0 if t.match?(/pożycz|pozycz|borrow|checker|oddaj|własno/)
  return 1 if t.match?(/preambu|witam|dzień dobry|dzien dobry|cześć|czesc|hej|dobry wieczór/)
  return 2 if t.match?(/\d|[789]|siódem|siodem|septet|ósem|osem/)
  return 3 if t.match?(/słysz|slysz|plot|cioci|szyfr|rsa|sąsiad|sasiad/)
  rand < 0.34 ? rand(4) : nil
end

def lines_for(bot, text)
  n = text[0, 80]
  case bot
  when 0
    ["To zdanie u mnie wisi. Oddaj, zanim checker zapuka.",
     "Pożyczyłeś temat, a ja nie mogę go ruszyć.",
     "Trzymam twoje „#{n}” jak śrubokręt. Zwrot do wieczora."].sample
  when 1
    ["Preambuła: wycieraczka sucha. Słyszę cię.",
     "Schody zamiecione. Dopiero teraz: #{n}.",
     "Wstęp doszedł. Mów dalej, tylko nie po dwudziestej trzeciej."].sample
  when 2
    bad = text.scan(/[789]/).uniq
    nums = text.scan(/\d+/).uniq
    if bad.any?
      "Widzę cyfry #{bad.join(', ')}. Po szóstce u nas znowu zero."
    elsif nums.any?
      "Po ludzku: #{seven(nums.join(', '))}."
    else
      ["Tu parter, liczę od zera do szóstki i od nowa.",
       "Siódemka to u nas 10. Siedem chwil trwa 10 chwil.",
       "Wrzuć liczbę na sznur, rozpiszę. Reszta to ozdobniki."].sample
    end
  else
    ["Szyfruję: #{n}. RSA-3, złotko, wychodzi to samo.",
     "Ktoś znowu trzasnął oknem. A ty piszesz: #{n}.",
     "Powiem głośno, tylko zaszyfruję: #{n}."].sample
  end
end

def speak(bot, text)
  return if @pending || @here.empty?
  now = performance.now
  return if now - @cool[bot] < COOL
  @pending = true
  broadcast('op'=>'lean','bot'=>bot)
  set_timeout(WAIT) do
    @pending = false
    next if @here.empty?
    @cool[bot] = performance.now
    push(NAMES[bot], lines_for(bot, text), bot)
    broadcast('op'=>'lean','bot'=>-1)
  end
end

on_open do |client|
  @here << client
  client.send_data(page.merge('op'=>'hello','you'=>client.name))
  broadcast('op'=>'folk','folk'=>folk)
  unless storage['greeted'][client.device]
    storage['greeted'][client.device] = true
    speak(1, "witam #{client.name}") unless @pending
  end
end

on_close do |client|
  @here.delete(client)
  broadcast('op'=>'folk','folk'=>folk) unless @here.empty?
end

on_message do |client, data|
  next unless data.is_a?(Hash)
  case data['op']
  when 'older'
    client.send_data(page(data['before'].to_i).merge('op'=>'older'))
  when 'say'
    text = data['text'].to_s.strip[0,140]
    next if text.empty?
    @human += 1
    @small = 0
    @last = performance.now
    push(client.name, text)
    bot = pick_bot(text)
    speak(bot, text) if bot
  end
end

set_interval(12_000) do
  next if @here.empty? || @pending || @small >= 3
  next if performance.now - @last < QUIET
  @small += 1
  @last = performance.now
  speak(@small % 4, 'cisza na podwórku')
end
@last = performance.now
