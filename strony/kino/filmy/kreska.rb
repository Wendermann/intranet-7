# Stół animacyjny: siedem barw na ujęcie, płaskie figury, 12,5 klatki na sekundę.
# `ruby strony/kino/filmy/kreska.rb` kręci od nowa wszystkie filmy z tego katalogu.
require 'json'

module Kreska
  W,H = 320,180
  STEP = 80
  PART = 6
  KEY = 4

  class Frame
    RUNS = 7.times.map { |c| (c.chr*W).b }
    attr_reader :data
    def initialize
      @data = ("\0"*(W*H)).b
      @m = [1.0,0.0,0.0,0.0,1.0,0.0]
    end
    def flood(c) = rect(W/2,H/2,W*3,H*3,c)
    def at(x,y,turn: 0,size: 1,wide: 1)
      old = @m
      a,b,c,d,e,f = old
      p,q = Math.cos(turn)*size,Math.sin(turn)*size
      @m = [(a*p+b*q)*wide,-a*q+b*p,a*x+b*y+c,(d*p+e*q)*wide,-d*q+e*p,d*x+e*y+f]
      yield
    ensure
      @m = old
    end
    # Wielokąt metodą wierszy, reguła parzystości.
    def poly(points,ink)
      a,b,c,d,e,f = @m
      dots = points.map { |x,y| [a*x+b*y+c,d*x+e*y+f] }
      low,high = dots.map(&:last).minmax
      ([low.round,0].max..[high.round,H-1].min).each do |row|
        y = row+0.5
        cuts = []
        dots.each_with_index do |(x1,y1),i|
          x0,y0 = dots[i-1]
          cuts << x0+(y-y0)*(x1-x0)/(y1-y0) if (y0 <= y) != (y1 <= y)
        end
        cuts.sort!.each_slice(2) { |from,to| span(row,from,to,ink) if to }
      end
    end
    def span(row,from,to,ink)
      from = [from.round,0].max
      n = [to.round,W].min-from
      return if n <= 0
      if ink.is_a?(Array)
        # Raster: co drugi piksel w szachownicę, z dwóch barw.
        n.times { |i| @data.setbyte(row*W+from+i,ink[(from+i+row) % 2]) }
      else @data.bytesplice(row*W+from,n,RUNS[ink],0,n)
      end
    end
    def rect(x,y,w,h,ink) = poly([[x-w/2.0,y-h/2.0],[x+w/2.0,y-h/2.0],[x+w/2.0,y+h/2.0],[x-w/2.0,y+h/2.0]],ink)
    def oval(x,y,rx,ry,ink) = poly(Kreska.arc(x,y,rx,ry,0,6.2832,28),ink)
    def disc(x,y,r,ink) = oval(x,y,r,r,ink)
    def limb(x1,y1,r1,x2,y2,r2,ink)
      a = Math.atan2(y2-y1,x2-x1)
      poly(Kreska.arc(x1,y1,r1,r1,a+1.571,a+4.712,8)+Kreska.arc(x2,y2,r2,r2,a-1.571,a+1.571,8),ink)
    end
    def line(points,wide,ink) = points.each_cons(2) { |(a,b),(c,d)| limb(a,b,wide,c,d,wide,ink) }
    # Wszystko poza kołem w jednej barwie: przesłona i latarka.
    def iris(x,y,r,ink)
      H.times do |row|
        k = r*r-(row+0.5-y)**2
        next span(row,0,W,ink) if k <= 0
        k = Math.sqrt(k)
        span(row,0,x-k,ink)
        span(row,x+k,W,ink)
      end
    end
    # Zamiana barw w kole: światło na tym, co już narysowane.
    def light(x,y,r,swap)
      table = 7.times.map { |c| swap.fetch(c,c) }.pack('C*')
      ([(y-r).ceil,0].max..[(y+r).floor,H-1].min).each do |row|
        k = Math.sqrt([r*r-(row+0.5-y)**2,0].max)
        a = [(x-k).round,0].max
        n = [(x+k).round,W].min-a
        @data.bytesplice(row*W+a,n,@data.byteslice(row*W+a,n).tr("\0\1\2\3\4\5\6",table)) if n > 0
      end
    end
  end

  def self.arc(x,y,rx,ry,from,to,n = 14) = (0..n).map { |i| a = from+(to-from)*i/n.to_f; [x+rx*Math.cos(a),y+ry*Math.sin(a)] }

  # Cyfry z jednej kreski w ramce od −1 do 1; `eyes` mówi, gdzie cyfra ma oczy.
  SHAPES = {
    0=>[[arc(0,0,0.58,0.92,-1.57,4.72,26)],[0,-0.42]],
    1=>[[[[-0.38,-0.5],[0.08,-0.9],[0.08,0.9]]],[0.08,-0.42]],
    2=>[[arc(0,-0.42,0.52,0.5,-3.0,0.6,14)+[[-0.52,0.88],[0.58,0.88]]],[0.02,-0.5]],
    3=>[[arc(-0.05,-0.45,0.5,0.45,-2.6,1.57,14)+arc(-0.05,0.45,0.58,0.47,-1.57,2.6,14)],[0.02,-0.46]],
    4=>[[[[0.28,0.92],[0.28,-0.9],[-0.56,0.36],[0.62,0.36]]],[0.06,-0.28]],
    5=>[[[[0.5,-0.9],[-0.36,-0.9],[-0.42,-0.12]]+arc(-0.02,0.36,0.54,0.54,-2.2,2.5,18)],[0.02,-0.62]],
    6=>[[[[0.36,-0.9],[-0.1,-0.62],[-0.46,-0.06]]+arc(0,0.38,0.52,0.52,-3.0,3.2,24)],[-0.1,-0.36]],
    8=>[[arc(0,-0.46,0.44,0.44,1.57,7.85,22),arc(0,0.42,0.56,0.5,-1.57,4.72,24)],[0,-0.48]]
  }

  # Cyfra-aktor: nogi, ręce, oczy. `x,y` to miejsce stóp, `size` połowa wzrostu tułowia.
  def self.actor(f,digit,x,y,size,ink: 5,line: 0,white: 6,walk: nil,turn: 0,lean: 0,eyes: 1,look: [0,0],arms: [2.4,0.75],brow: nil,mouth: nil,legs: 0.62,wide: 1,hop: 0)
    strokes,(ex,ey) = SHAPES[digit]
    f.at(x,y-hop,turn:,size:,wide:) do
      hip = -legs
      2.times do |i|
        side = i*2-1
        phase = walk ? walk+i*Math::PI : 0
        foot = side*0.24+(walk ? Math.sin(phase)*0.36 : 0)
        up = walk ? [Math.cos(phase),0].max*0.24 : 0
        f.line([[side*0.2,hip-0.15],[(side*0.22+foot)/2+0.05,hip/2-up*0.6],[foot,-0.07-up]],0.065,line)
        f.limb(foot-0.03,-0.07-up,0.09,foot+0.19,-0.06-up,0.075,line)
      end
      f.at(0,hip-0.94,turn: lean) do
        arms.each_with_index do |a,i|
          next unless a
          a,b = a.is_a?(Array) ? a : [a,a]
          sx,sy = (i*2-1)*0.4,0.05
          mx,my = sx+Math.cos(a)*0.42,sy+Math.sin(a)*0.42
          f.line([[sx,sy],[mx,my],[mx+Math.cos(b)*0.36,my+Math.sin(b)*0.36]],0.065,line)
          f.disc(mx+Math.cos(b)*0.4,my+Math.sin(b)*0.4,0.11,line)
        end
        strokes.each { |s| f.line(s,0.27,line) }
        strokes.each { |s| f.line(s,0.185,ink) }
        2.times do |i|
          at = ex+(i-0.5)*0.42
          if eyes > 0.2
            f.disc(at,ey,0.225,line)
            f.oval(at,ey,0.18,0.18*[eyes,1].min,white)
            f.disc(at+look[0]*0.08,ey+look[1]*0.08,0.085*[eyes,1.4].min,line)
          else f.line([[at-0.15,ey],[at,ey+0.06],[at+0.15,ey]],0.045,line)
          end
          f.line([[at-0.17,ey-0.27-brow*(i*2-1)*0.12],[at+0.17,ey-0.27+brow*(i*2-1)*0.12]],0.045,line) if brow
        end
        f.line(arc(ex,ey+0.3-[mouth,0].min*0.12,0.16,0.12*mouth,0.3,2.84,8),0.045,line) if mouth
        yield f if block_given?
      end
    end
  end

  class Film
    attr_reader :name,:title,:shots,:notes,:lines,:cues
    def initialize(name,title)
      @name,@title,@shots,@notes,@lines,@cues = name,title,[],[],[],[]
      instance_eval(File.read(File.join(__dir__,name+'.rb')),name+'.rb')
    end
    def shot(from,to,inks,&draw) = @shots << [from,to,inks,draw]
    def note(at,long,who,pitch,loud) = @notes << [(at*1000).round,long,who,pitch,loud]
    def tune(at,beat,who,pitches,loud,long: nil) = pitches.each_with_index { |p,i| note(at+i*beat,long || beat*0.9,who,p,loud) if p }
    def say(from,to,text) = @lines << [(from*1000).round,(to*1000).round,text]
    # Co mówi sala: [kiedy, kto z kolei, tekst].
    def cue(at,who,text) = @cues << [(at*1000).round,who,text]
    def ease(k) = (k = k.clamp(0.0,1.0); k*k*(3-2*k))
    def part(t,from,to) = ease((t-from)/(to-from).to_f)
    def actor(f,*args,**named,&more) = Kreska.actor(f,*args,**named,&more)
    def arc(...) = Kreska.arc(...)
    def digit(f,n,x,y,size,ink,wide = 0.2) = f.at(x,y,size:) { SHAPES[n][0].each { |s| f.line(s,wide,ink) } }
    def length = @shots.map { |s| s[1] }.max

    # Klatka: znacznik (1 pełna, 2 z paletą), paleta, długość, a potem bajty „różnica modulo 7 razy ile”.
    def pack(now,old,inks,key)
      out = [(key ? 1 : 0)+(inks ? 2 : 0)].pack('C')
      out << [inks.map { |c| c.delete('#') }.join].pack('H*') if inks
      old = ("\0"*now.bytesize).b if key
      body,run,last = ''.b,0,nil
      flush = -> { run < 32 ? body << (last << 5 | run-1) : body << [last << 5 | 31,run].pack('Cv') }
      same = now == old
      H.times do |y|
        a = now.byteslice(y*W,W)
        b = old.byteslice(y*W,W)
        if a == b
          (flush.() if last && last != 0; run = 0) unless last == 0
          last = 0
          run += W
          (extra = run-65_000; run = 65_000; flush.(); run = extra) if run > 65_000
          next
        end
        W.times do |x|
          d = (a.getbyte(x)-b.getbyte(x)) % 7
          if d == last && run < 65_000 then run += 1
          else
            flush.() if last
            last,run = d,1
          end
        end
      end
      flush.() unless last == 0 || same
      out << [body.bytesize].pack('v') << body
    end
    def shoot
      old = shown = nil
      frames = (length*1000/STEP).round.times.map do |i|
        t = i*STEP/1000.0
        from,_,inks,draw = @shots.reverse.find { |s| s[0] <= t+1e-6 }
        frame = Frame.new
        inks = inks.call(t-from) if inks.is_a?(Proc)
        instance_exec(frame,t-from,t,&draw)
        key = (i % (PART*KEY)).zero?
        data = pack(frame.data,old,key || inks != shown ? inks : nil,key)
        old,shown = frame.data,inks
        yield frame.data,inks,i if block_given?
        data
      end
      parts = frames.each_slice(PART).map(&:join)
      { title: @title,step: STEP,part: PART,key: KEY,long: frames.size*STEP,lines: @lines,cues: @cues.sort,
        notes: @notes.sort,parts: parts.map { |p| [p].pack('m0') } }
    end
  end
  def self.dim(inks,k,to = '#0a0a10')
    inks.map { |c| '#'+[1,3,5].map { |i| (c[i,2].hex+(to[i,2].hex-c[i,2].hex)*k).round.to_s(16).rjust(2,'0') }.join }
  end
  FILMS = {'rozbieg'=>'Rozbieg','osemka'=>'Ósemka','dziesiatka'=>'Dziesiątka','cma'=>'Ćma na Księżycu'}
end

if $PROGRAM_NAME == __FILE__
  (ARGV.empty? ? Kreska::FILMS.keys : ARGV).map do |name|
    fork do
      film = Kreska::Film.new(name,Kreska::FILMS.fetch(name)).shoot
      File.write(File.join(__dir__,name+'.json'),JSON.generate(film))
      puts format('%-11s %4.1f s, %3d KB strumienia, najdłuższa porcja %4.1f KB',name,film[:long]/1000.0,film[:parts].sum(&:size)/1024,film[:parts].map(&:size).max/1024.0)
    end
  end.each { |pid| Process.wait(pid) }
end
