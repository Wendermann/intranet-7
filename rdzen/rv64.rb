module RV64
  MASK = (1<<64)-1
  BAD = 'Nieznana instrukcja RV64IM'
  BOUNDS = 'Adres poza pamięcią RV64IM lub niewyrównany PC'
  LIMIT = 'Przekroczono limit kroków RV64IM'
  ERRORS = [nil,BAD,BOUNDS,LIMIT].freeze
  LIB = ENV.fetch('INTRANET_RV64',File.expand_path('../okna/target/release/examples/librv64.so',__dir__))
  NATIVE = begin
    if File.file?(LIB)
      require 'fiddle'
      handle = Fiddle.dlopen(LIB)
      Fiddle::Function.new(handle['rv64_run'],[Fiddle::TYPE_VOIDP,Fiddle::TYPE_VOIDP,Fiddle::TYPE_SIZE_T],
                           Fiddle::TYPE_INT,need_gvl: true)
    end
  rescue LoadError, Fiddle::DLError
    nil
  end

  class Memory
    attr_reader :size
    def initialize(size,native: NATIVE)
      @size = size
      if native
        @ram = Fiddle::Pointer.malloc(size,Fiddle::RUBY_FREE)
        @ram[0,size] = "\0".b*size
        @state = Fiddle::Pointer.malloc(34*8,Fiddle::RUBY_FREE)
      else
        @ram = "\0".b*size
      end
    end

    def check(i,n)
      raise BOUNDS unless i.is_a?(Integer) && n.is_a?(Integer) && i >= 0 && n >= 0 && i+n <= @size
    end
    def read(i,n)
      check(i,n)
      @ram[i,n]
    end
    def write(i,bytes)
      bytes = bytes.pack('C*') if bytes.is_a?(Array)
      raise TypeError unless bytes.is_a?(String)
      check(i,bytes.bytesize)
      @ram[i,bytes.bytesize] = bytes.b
    end
    {u8:'C',i8:'c',u16:'v',i16:'s<',u32:'V',i32:'l<',u64:'Q<',i64:'q<',f32:'e',f64:'E'}.each do |type,fmt|
      n = [0].pack(fmt).size
      define_method(type) { |i| read(i,n).unpack1(fmt) }
      define_method("write_#{type}") { |i,x| write(i,[x].pack(fmt)) }
    end
    def pixels(i,canvas)
      values = read(i,canvas.width*canvas.height).bytes
      raise 'Piksel poza paletą S7' if values.any? { |v| v > 6 }
      canvas.pixels.replace(values)
      canvas.present
    end

    def execute(r)
      return interpret(r) unless @state
      @state[0,272] = r.pack('Q34')
      result = NATIVE.call(@state,@ram,@size)
      r.replace(@state[0,272].unpack('Q34'))
      raise ERRORS.fetch(result) unless result.zero?
    end

    private
    def signed(x,bits = 64)
      sign = 1 << (bits-1)
      (x & (sign-1)) - (x & sign)
    end

    def multiply(f,a,b,word)
      raise BAD if word && f.between?(1,3)
      case f
      when 0 then a*b
      when 1 then (signed(a)*signed(b)) >> 64
      when 2 then (signed(a)*b) >> 64
      when 3 then (a*b) >> 64
      else
        bits = word ? 32 : 64
        a,b = signed(a,bits),signed(b,bits) if f.even?
        return f < 6 ? -1 : a if b.zero?
        rem = a.remainder(b)
        f < 6 ? (a-rem)/b : rem
      end
    end

    def alu(op,f,top,a,b)
      word = op & 8 != 0
      reg = op & 32 != 0
      if word
        a &= 0xffffffff
        b &= 0xffffffff
      end
      return multiply(f,a,b,word) if reg && top == 1
      top &= ~1 unless reg || word
      raise BAD if reg && top != 0 && !(top == 32 && [0,5].include?(f))
      shift = b & (word ? 31 : 63)
      case f
      when 0 then reg && top == 32 ? a-b : a+b
      when 1
        raise BAD unless top.zero?
        a << shift
      when 5
        raise BAD unless top.zero? || top == 32
        (top.zero? ? a : signed(a,word ? 32 : 64)) >> shift
      else
        raise BAD if word
        case f
        when 2 then signed(a) < signed(b) ? 1 : 0
        when 3 then a < b ? 1 : 0
        when 4 then a ^ b
        when 6 then a | b
        when 7 then a & b
        end
      end
    end

    LOAD = %w[c s< l< Q< C v V].freeze
    STORE = %w[C v V Q<].freeze
    def interpret(r)
      loop do
        pc = r[32]
        raise BOUNDS unless pc%4 == 0 && pc+4 <= @size
        return if pc.between?(4,520)
        raise LIMIT if r[33].zero?
        r[33] -= 1
        i = @ram.unpack1('V',offset: pc)
        op,f,rd = i & 127,i>>12 & 7,i>>7 & 31
        a,b = r[i>>15 & 31],r[i>>20 & 31]
        imm = signed(i>>20,12)
        dest = pc+4
        case op
        when 0x37,0x17
          v = signed(i & ~4095,32) + (op == 0x17 ? pc : 0)
        when 0x6f
          off = (i>>31<<20) | (i & 0xff000) | (i>>9 & 0x800) | (i>>20 & 0x7fe)
          v,dest = dest,pc+signed(off,21)
        when 0x67
          raise BAD unless f.zero?
          v,dest = dest,(a+imm) & ~1
        when 0x63
          take = case f
                 when 0 then a == b
                 when 1 then a != b
                 when 4 then signed(a) < signed(b)
                 when 5 then signed(a) >= signed(b)
                 when 6 then a < b
                 when 7 then a >= b
                 else raise BAD
                 end
          off = (i>>31<<12) | (i<<4 & 0x800) | (i>>20 & 0x7e0) | (i>>7 & 30)
          dest = pc+signed(off,13) if take
          rd = 0
        when 3
          raise BAD if f == 7
          v = read((a+imm)&MASK,1<<(f&3)).unpack1(LOAD[f])
        when 0x23
          raise BAD if f > 3
          write((a+signed((i>>25<<5)|rd,12))&MASK,[b].pack(STORE[f]))
          rd = 0
        when 0x13,0x1b,0x33,0x3b
          v = alu(op,f,i>>25,a,op < 32 ? imm & MASK : b)
          v = signed(v,32) if op & 8 != 0
        when 15
          raise BAD if f > 1
          rd = 0
        else raise BAD
        end
        r[rd] = v & MASK unless rd.zero?
        r[32] = dest & MASK
      end
    end
  end
end
