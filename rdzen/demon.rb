require_relative 'rdzen'

class Daemon
  def now = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  def initialize
    @path = ENV.fetch('INTRANET_SOCK',File.join(ENV.fetch('INTRANET_DANE','dane'),'rdzen.sock'))
    @lock = File.open(@path+'.lock','a')
    exit unless @lock.flock(File::LOCK_EX | File::LOCK_NB)
    @core = Core.new
    File.unlink(@path) if File.socket?(@path)
    @server = UNIXServer.new(@path)
    @clients,@buffers = {},{}
    @last = now
  end
  def disconnect(io)
    c = @clients.delete(io)
    return unless c
    @buffers.delete(io)
    @core.clients.delete(c)
    c.close_tabs
    io.close
    @finish = now+3 if @clients.empty?
  end
  def read(io)
    if io == @server
      sock = @server.accept
      @clients[sock] = Client.new(@core)
      @buffers[sock] = ''.b
      @finish = nil
      return
    end
    buf = @buffers[io]
    buf << io.read_nonblock(65536)
    take_lines(io)
  rescue IO::WaitReadable
    take_lines(io)
  rescue EOFError, SystemCallError, JSON::ParserError
    disconnect(io)
  end
  # Nie opróżniaj całego bufora naraz: przy przeciąganiu kolejka zdarzeń
  # zatrzymywała zegar i historia czatu spóźniała się o kilka sekund.
  def take_lines(io)
    buf = @buffers[io]
    return unless buf
    n = 0
    while n < 8 && (i = buf.index("\n"))
      line = buf.slice!(0,i+1).force_encoding('UTF-8')
      n += 1
      next unless line.start_with?('--- ') && line.valid_encoding?
      msg = JSON.parse(line.delete_prefix('--- '),symbolize_names: true)
      @clients[io].handle(msg) if msg.is_a?(Hash)
    end
  rescue EOFError, SystemCallError, JSON::ParserError
    disconnect(io)
  end
  def pending_lines?
    @buffers.any? { |_,buf| buf.include?("\n") }
  end
  def write(io)
    buf = @clients[io]&.out
    buf.slice!(0,io.write_nonblock(buf)) if buf && !buf.empty?
  rescue IO::WaitWritable
    nil
  rescue SystemCallError
    disconnect(io)
  end
  def run
    %w[INT TERM].each { |sig| Signal.trap(sig) { @stop = true } }
    until @stop || @finish && now >= @finish
      time = now
      @core.tick((time-@last)*1000,time)
      @last = time
      writers = @clients.filter_map { |io,c| io unless c.out.empty? }
      clock = @core.clock
      delay = @core.clients.any?(&:tracer?) || @core.clients.any?(&:dirty?) ? 0.067 : 1.0
      if clock.playing && clock.queue.first
        delay = [delay,(clock.queue.first[0]-clock.now)/(1000*clock.speed)].min
      end
      delay = [delay,@finish-now].min if @finish
      delay = 0 if pending_lines?
      readers,ready = IO.select([@server]+@clients.keys,writers,nil,[delay,0].max)
      time = now
      @core.tick((time-@last)*1000,time)
      @last = time
      readers&.each { |io| read(io) }
      @clients.each_key { |io| take_lines(io) }
      ready&.each { |io| write(io) }
    end
  ensure
    @core.persist
    @server.close
    File.unlink(@path) if File.socket?(@path)
  end
end
