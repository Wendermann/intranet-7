require 'yaml'
require 'json'
require 'fileutils'
require 'socket'
require 'timeout'

module Crypto
  module_function

  def product(x,y)
    result = 0
    while y > 0
      result += x if y & 1 == 1
      result -= 6 if result >= 6
      x <<= 1
      x -= 6 if x >= 6
      y >>= 1
    end
    result
  end

  def power(m, e)
    r = 1
    while e > 0
      r = product(r,m) if e & 1 == 1
      m = product(m,m)
      e >>= 1
    end
    r
  end

  def root(p, degree)
    n = 0
    n += 1 while (n + 1)**degree <= p << (2 * degree)
    n & 3
  end

  IV = [2,3,5,7,11,13,17,19].map { |p| root(p, 2) }
  K = [2,3,5,7,11,13,17,19,23,29,31,37,41,43,47,53].map { |p| root(p, 3) }
  def rot(x) = ((x << 1) | (x >> 1)) & 3
  # Ten sam 2-bitowy SHA: słowa po 2 bity, te same rundy. Klucz memo jest zamrożoną kopią.
  SHA_MEMO = {}
  def sha(text)
    key = text.to_s
    hit = SHA_MEMO[key]
    return hit if hit
    key = -key unless key.frozen?
    data = key.b
    n = data.bytesize
    data += "\x80".b
    data << 0 while (data.bytesize * 8 + 16) % 32 != 0
    data << (((n * 8) >> 8) & 255) << ((n * 8) & 255)
    s0,s1,s2,s3,s4,s5,s6,s7 = IV
    data.unpack('N*').each do |block|
      a,b,c,d,e,f,g,h = s0,s1,s2,s3,s4,s5,s6,s7
      i = 0
      while i < 16
        word = (block >> (30 - 2 * i)) & 3
        ch = (e & f) ^ (~e & g)
        maj = (a & b) ^ (b & c) ^ (c & a)
        t = h + (rot(e) ^ e ^ (e >> 1)) + ch + K[i] + word
        a,b,c,d,e,f,g,h = (t + (rot(a) ^ a ^ ((a << 1) & 3)) + maj) & 3, a, b, c, (d + t) & 3, e, f, g
        i += 1
      end
      s0,s1,s2,s3,s4,s5,s6,s7 = (s0+a)&3,(s1+b)&3,(s2+c)&3,(s3+d)&3,(s4+e)&3,(s5+f)&3,(s6+g)&3,(s7+h)&3
    end
    value = s0 ^ s1 ^ s2 ^ s3 ^ s4 ^ s5 ^ s6 ^ s7
    SHA_MEMO.clear if SHA_MEMO.size >= 512
    SHA_MEMO[key] = value
  end

  def cert(subject)
    digest = sha("#{subject}|Urząd 7|6|3")
    {subject:, issuer: 'Urząd 7', n: 6, e: 3, sha: digest, signature: power(digest, 3),
     note: 'RSA-3 nie zapewnia poufności. SHA-2 ma tylko cztery wyniki.'}
  end

  def valid?(c, subject)
    sig = c[:signature]
    c.values_at(:subject,:issuer,:n,:e) == [subject,'Urząd 7',6,3] &&
      sig.is_a?(Integer) && sig.between?(0,5) &&
      c[:sha] == sha("#{subject}|Urząd 7|6|3") && power(sig,3) == c[:sha]
  end

  ENC = Array.new(256) do |b|
    [6,4,2,0].reduce(0) { |word,s| (word << 3) | power((b >> s)&3,3) }
  end
  DEC = ENC.each_with_index.to_h
  def encrypt(str)
    bytes = String.new(encoding: Encoding::BINARY)
    str.each_byte.each_slice(2) do |a,b|
      left,right = ENC[a],ENC[b.to_i]
      bytes << (left >> 4) << (((left & 15) << 4) | (right >> 8))
      bytes << (right & 255) if b
    end
    bytes
  end

  def words(bytes)
    raise 'Niepełny blok' if bytes.bytesize % 3 == 1
    bytes.each_byte.each_slice(3) do |a,b,c|
      yield (a << 4) | (b >> 4)
      yield ((b & 15) << 8) | c if c
    end
  end

  def decrypt(bytes)
    raise 'Niepoprawne dopełnienie' if bytes.bytesize % 3 == 2 && (bytes.getbyte(-1) & 15) != 0
    plain = String.new(encoding: Encoding::BINARY)
    words(bytes) { |word| plain << DEC.fetch(word) }
    plain
  end

  def digits(bytes)
    text = +''
    words(bytes) { |word| text << format('%04o',word) }
    text
  end
end

module Address
  module_function

  def valid?(addr) = /\A[0-6](?:\.[0-6]){4}(?::[1-6])*\z/.match?(addr)
  def under?(a, prefix) = a == prefix || a.start_with?(prefix + ':')
  def free?(a, used) = used.none? { |b| under?(a,b) || under?(b,a) }

  # 6 jest zawsze przejściem do kolejnego poziomu puli.
  def allocate(used, kind = 'service', base = '')
    digits = {'router'=>%w[1 3 4 5], 'service'=>%w[3 4 5]}.fetch(kind, %w[2 3 4 5])
    loop do
      digits.each { |d| return base+d if free?(base+d, used) }
      raise 'Zajęte rozszerzenie puli' if used.any? { |u| under?(base+'6', u) }
      base += '6:'
    end
  end

  def grants(text)
    list = text.to_s.split(/[ ,]+/)
    raise 'Niepoprawne uprawnienia' if list.empty? || list.any? { |g| !/\A[3-6](?::[1-6])*(?::0)?\z/.match?(g) }
    list
  end

  def leaf(n)
    bits = n.to_s(2)
    '6:'*(bits.length-1) + bits.tr('01','34').chars.join(':')
  end

  def page(grant, index)
    grants(grant).each do |g|
      root = g.delete_suffix(':0')
      return root if index.zero?
      index -= 1
      return root + ':' + leaf(index+1) if g.end_with?(':0')
    end
    nil
  end
end

class Store
  attr_reader :dir, :data
  def initialize(dir)
    @dir = dir
    FileUtils.mkdir_p(dir)
    @data = read('stan') || {'history'=>[], 'favorites'=>[], 'local'=>{}, 'services'=>{}}
  end

  def path(name)
    raise 'Niepoprawna nazwa' unless /\A[[:alnum:] _-]+\z/.match?(name)
    File.join(dir, name+'.json')
  end

  def read(name)
    file = path(name)
    JSON.parse(File.read(file)) if File.file?(file)
  end

  def write(name = 'stan', obj = data)
    file = path(name)
    File.write(file+'.tmp', JSON.generate(obj))
    File.rename(file+'.tmp', file)
  end
end

class Clock
  attr_accessor :mode, :playing, :speed
  attr_reader :now, :queue, :limit
  def initialize
    @now, @seq, @queue = 0.0, 0, []
    @mode, @playing, @speed = 'real', true, 1.0
  end

  def after(ms, delivery = false, &fn)
    item = [now + ms, @seq += 1, delivery, fn]
    queue.insert(queue.bsearch_index { |x| x[0] > item[0] } || queue.size, item)
    item
  end

  def advance(ms, step: false)
    limit = now + ms
    @limit = limit
    while queue.first && queue.first[0] <= limit
      @now, _, delivery, fn = queue.shift
      fn.call
      return if step && delivery
    end
    @now = limit
  ensure
    @limit = nil
  end

  def step
    # Także w pustej sieci krok musi kiedyś wrócić.
    limit = now + 10_000
    loop do
      delivery = queue.find { |item| item[2] }
      return advance(delivery[0]-now,step: true) if delivery
      return if queue.empty? || queue.first[0] > limit
      @now, _, _, fn = queue.shift
      fn.call
    end
  end
end
