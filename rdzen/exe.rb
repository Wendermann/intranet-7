require_relative 'pe'
require_relative 'rv64'

class Programs
  def initialize(console)
    @console,@files,@partial = console,{},{}
  end

  def receive(doc)
    name = doc.fetch('program')
    bytes = @partial[name] ||= ''.b
    raise 'Zły fragment EXE' unless bytes.size == doc.fetch('offset')
    bytes << doc.fetch('base64').unpack1('m0')
    raise 'Za duży EXE' if bytes.size > PE::MAX
    @files[name] = @partial.delete(name).freeze if doc.fetch('last')
  end

  def instantiate_streaming(name,imports = {},&block)
    bytes = @files.fetch(name) { raise "Brak programu w strumieniu: #{name}" }
    instance = Instance.new(bytes,imports,console: @console)
    block ? block.call(instance) : instance
  end

  class Instance
    STEPS = 2_000_000
    attr_reader :exports,:memory

    def initialize(bytes,imports = {},console: nil,native: RV64::NATIVE)
      image = PE.decode(bytes)
      @memory = RV64::Memory.new(PE::RAM,native:)
      memory.write(PE::BASE,bytes.byteslice(0,PE::HEADER))
      image.sections.each { |rva,data| memory.write(PE::BASE+rva,data) }
      @host = {}
      PE.slots(image.imports) do |dll,name,offset|
        gate = 8+4*@host.size
        @host[gate] = resolve(dll,name,imports,console)
        memory.write_u64(PE::BASE+PE::IAT+offset,gate)
      end
      instance = self
      @exports = Class.new(BasicObject) do
        image.exports.each do |name,rva|
          define_method(name) { |*args| instance.invoke(PE::BASE+rva,args) }
        end
      end.allocate
    end

    def resolve(dll,name,imports,console)
      if dll == 'KERNEL32.dll'
        case name
        when 'ExitProcess' then return :exit
        when 'WriteConsoleA'
          return lambda do |_handle,ptr,n,written,_reserved|
            raise 'Za długi tekst konsoli' unless n.between?(0,4096)
            console&.log(memory.read(ptr,n).force_encoding('UTF-8').scrub)
            memory.write_u32(written,n) unless written.zero?
            1
          end
        end
      else
        group = imports[dll] || imports[dll.delete_suffix('.dll').to_sym]
        group ||= imports if dll == 'env.dll'
        fn = group && (group[name] || group[name.to_sym])
        return fn if fn.respond_to?(:call) && fn.respond_to?(:arity)
      end
      raise "Brak DLL lub funkcji: #{dll}!#{name}"
    end

    def signed(x) = x[63] == 1 ? x-(1<<64) : x

    def invoke(pc,args)
      raise 'Najwyżej 8 argumentów' if args.size > 8
      raise 'Instancja EXE jest zajęta' if @busy
      begin
        @busy = true
        r = Array.new(34,0)
        r[1],r[2],r[32],r[33] = 4,memory.size,pc,STEPS
        args.each_with_index { |x,i| r[10+i] = Integer(x) & RV64::MASK }
        loop do
          memory.execute(r)
          return signed(r[10]) if r[32] == 4
          fn = @host.fetch(r[32]) { raise 'Nieznany adres importu' }
          return signed(r[10]) if fn == :exit
          raise RV64::LIMIT if r[33].zero?
          r[33] -= 1
          count = fn.arity.negative? ? 8 : fn.arity
          raise 'Najwyżej 8 argumentów importu' if count > 8
          result = fn.call(*r[10,count].map { |x| signed(x) })
          r[10] = Integer(result || 0) & RV64::MASK
          r[32] = r[1]
        end
      ensure
        @busy = false
      end
    end
  end
end
