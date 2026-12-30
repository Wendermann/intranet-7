module Directory
  def network_of(id)
    d = net.nodes.fetch(id)
    d[:parent] || id
  end

  def full_url(word,id)
    "> #{word} #{net.nodes[id][:name]} #{net.nodes[network_of(id)][:name]}"
  end

  def numeric?(word)
    base,*tail = word.split(':',-1)
    digits = base.to_s.split('.',-1)
    digits.size == 5 && digits.all? { |d| d.size == 1 && '0123456'.include?(d) } &&
      tail.all? { |d| d.size == 1 && '0123456'.include?(d) }
  end

  # String#split(' ') w Ruby potraktowałoby też inne białe znaki jak spacje.
  def url_parts(url)
    rest = url.delete_prefix('> ')
    parts = []
    while (pos = rest.index(' '))
      parts << rest[0...pos]
      rest = rest[(pos+1)..]
    end
    parts << rest
  end

  def absolute(url)
    return url unless url.is_a?(String) && url.start_with?('> ')
    parts = url_parts(url)
    device = state[:device]
    return url unless net.nodes[device]
    if parts.size == 1 && !numeric?(parts.first)
      full_url(parts.first,device)
    elsif parts.size == 2
      "#{url} #{net.nodes[network_of(device)][:name]}"
    else
      url
    end
  end

  def short_url(word,id)
    here = state[:device]
    return "> #{word}" if here == id && !numeric?(word)
    return "> #{word} #{net.nodes[id][:name]}" if network_of(here) == network_of(id)
    full_url(word,id)
  end

  # Tylko własne strony i zawartość odebranych ogłoszeń. Router nie indeksuje
  # usług podsieci za sąsiednim routerem.
  def known_by(observer,network)
    d = net.nodes.fetch(observer)
    offers = d[:names].select do |n|
      n[:state] != 'rejected' && network_of(n[:from]) == network
    end
    offers = offers.group_by { |n| n[:word] }.values.map do |group|
      group.find { |n| n[:state] == 'accepted' } || group.first
    end
    offers.unshift(from: observer,services: net.services(observer)) if d[:on]
    offers.flat_map do |offer|
      id = offer[:from]
      Array(offer[:services]).map do |page|
        page.merge(url: full_url(page[:word],id),device: id,network: network)
      end
    end
  end

  def fold(text) = text.to_s.downcase.tr('ąćęłńóśźż','acelnoszz')
  def ranked(rows,query)
    needle = fold(query.delete_prefix('> ')).strip
    terms = needle.split
    rows.filter_map do |row|
      word,title,url,desc = row.values_at(:word,:title,:url,:description).map { |v| fold(v) }
      text = [title,url,desc].join(' ')
      next unless terms.all? { |t| text.include?(t) }
      score = if [word,title].include?(needle)
                0
              elsif word.start_with?(needle) || title.start_with?(needle)
                1
              elsif title.include?(needle) || url.include?(needle)
                2
              else
                3
              end
      [[score,row[:local] ? 0 : 1,title,url],row]
    end.sort_by(&:first).map(&:last).uniq { |r| r[:url] }
  end

  def local_rows
    device = state[:device]
    known_by(device,network_of(device)).map { |r| r.merge(local: true,source: 'Twoja podsieć') }
  end

  def rejected?(row)
    return false if row[:device] == state[:device]
    net.nodes[state[:device]][:names].any? do |n|
      n[:state] == 'rejected' && [row[:device],row[:network]].include?(n[:from])
    end
  end

  def suggest(text)
    rows = local_rows.reject { |r| rejected?(r) }
    blocked = net.nodes[state[:device]][:names].filter_map do |n|
      full_url('',n[:from]).delete_prefix('> ') if n[:state] == 'rejected'
    end
    %w[favorites history].each do |key|
      @core.store.data[key].each do |item|
        next if item['url'].start_with?('> ') && item['url'].end_with?(*blocked)
        rows << {title: item['title'],url: item['url'],source: key == 'favorites' ? 'Zakładki' : 'Historia'}
      end
    end
    emit('suggestions',query: text,results: ranked(rows,text).first(6))
  end

  def publish_search
    return unless state[:state] == 'search'
    rows = (local_rows + @remote.values.flatten).reject { |row| rejected?(row) }
    result = {query: @query,results: ranked(rows,@query),pending: @pending.values}
    return if @last_results == result
    @last_results = result
    emit('search',**result)
  end

  # Pyta routery wszystkich innych sieci. Zwraca {id => nazwa} zapytanych, a blok
  # dostaje wiersze każdej sieci osobno, w miarę odpowiedzi.
  def ask_networks(query)
    device,gen = state[:device],@generation
    asked = net.nodes.values.select do |d|
      d[:kind] == 'router' && d[:address] && d[:on] && d[:id] != network_of(device) && !rejected?(network: d[:id])
    end.to_h { |d| [d[:id],d[:name]] }
    asked.each do |router,name|
      net.send_packet(device,router,'PYTANIE',JSON.generate(query: query)) do |request|
        next unless gen == @generation && net.nodes[router]
        rows = ranked(known_by(router,router),JSON.parse(request).fetch('query'))
        net.send_packet(router,device,'PYTANIE',JSON.generate(results: rows)) do |reply|
          next unless gen == @generation
          yield router,JSON.parse(reply,symbolize_names: true)[:results].map { |r| r.merge(source: name) }
        end
      end
    end
    asked
  end

  def search(query)
    @query,@remote,@pending,@last_results = query,{},{},nil
    state[:title] = "Szukaj: #{query}"
    status('search','Wyniki wyszukiwania')
    gen = @generation
    @pending = ask_networks(query) do |router,rows|
      next unless @pending.delete(router)
      @remote[router] = rows
      publish_search
    end
    publish_search
    clock.after(10_000) do
      if gen == @generation && !@pending.empty?
        @pending.clear
        publish_search
      end
    end
  end

  # Spis miejsc dla skryptu strony: od razu to, co znane, potem każda zmiana.
  def discover(&block)
    if @explorers
      @explorers << block
      block.call(@places) if @places
    else
      @explorers,@found,@silent = [block],{},{}
      explore(@generation)
    end
  end

  # Ukryta karta nie pyta. Sieć, która milczała przez całą rundę, znika ze spisu.
  def explore(gen)
    return unless gen == @generation
    unless hidden?
      @silent.each_key { |router| @found.delete(router) }
      @silent = ask_networks('') do |router,rows|
        @silent.delete(router)
        @found[router] = rows
        publish_places
      end
      @found.keep_if { |router,_| @silent.key?(router) }
      publish_places
    end
    clock.after(7000) { explore(gen) }
  end

  def publish_places
    return unless @explorers
    rows = (local_rows+@found.values.flatten).reject { |row| rejected?(row) || !net.nodes[row[:device]] }
    places = rows.uniq { |r| r[:url] }.sort_by { |r| r[:address] }.map do |r|
      r.slice(:word,:title,:description,:url,:address,:ring).transform_keys(&:to_s)
       .merge('device'=>net.nodes[r[:device]][:name],'network'=>net.nodes[r[:network]][:name],
              'here'=>r[:address] == @page&.dig(:address))
    end
    return if places == @places
    @places = places
    @explorers.each { |block| block.call(places) }
  end

  # Webring: następne, poprzednie albo losowe miejsce z `ring: true`, według adresów.
  def ride(step)
    return if @riding
    @riding = step
    discover {}
    depart(@generation,clock.now+1500)
  end

  def depart(gen,deadline)
    return unless gen == @generation
    return clock.after(50) { depart(gen,deadline) } if !@silent.empty? && clock.now < deadline
    ring = Array(@places).select { |r| r['ring'] }
    here = ring.index { |r| r['here'] }
    target = if @riding == :random
               ring.reject { |r| r['here'] }.sample
             elsif here
               ring[(here+@riding)%ring.size]
             else
               ring[@riding > 0 ? 0 : -1]
             end
    @riding = nil
    target && !target['here'] ? navigate(target['url']) : view.warn('Pierścień jest na razie pusty')
  end
end
