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

  def search(query)
    @query,@remote,@pending,@last_results = query,{},{},nil
    state[:title] = "Szukaj: #{query}"
    status('search','Wyniki wyszukiwania')
    device,gen = state[:device],@generation
    local = network_of(device)
    net.nodes.each do |id,d|
      next unless d[:kind] == 'router' && d[:address] && d[:on] && id != local
      next if rejected?(network: id)
      @pending[id] = d[:name]
    end
    publish_search
    @pending.keys.each do |router|
      net.send_packet(device,router,'PYTANIE',JSON.generate(query: query)) do |request|
        next unless gen == @generation && @pending.key?(router)
        term = JSON.parse(request).fetch('query')
        rows = ranked(known_by(router,router),term)
        net.send_packet(router,device,'PYTANIE',JSON.generate(results: rows)) do |reply|
          next unless gen == @generation && (name = @pending.delete(router))
          @remote[router] = JSON.parse(reply,symbolize_names: true)[:results].map { |r| r.merge(source: name) }
          publish_search
        end
      end
    end
    clock.after(10_000) do
      if gen == @generation && !@pending.empty?
        @pending.clear
        publish_search
      end
    end
  end
end
