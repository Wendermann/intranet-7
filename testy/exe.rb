require 'minitest/autorun'
require 'tmpdir'
require 'open3'
require_relative '../rdzen/exe'

class ExeTest < Minitest::Test
  ROOT = File.expand_path('..',__dir__)
  EXE = File.binread("#{ROOT}/strony/proba/glos.exe")
  BACKENDS = [false,RV64::NATIVE].compact

  def compile(source)
    Dir.mktmpdir do |dir|
      File.write("#{dir}/a.c",source)
      out,err,status = Open3.capture3("#{ROOT}/bin/zbuduj-exe",'a.c','a.exe',chdir: dir)
      assert status.success?,out+err
      yield "#{dir}/a.exe" if block_given?
      File.binread("#{dir}/a.exe")
    end
  end

  def test_pe
    bytes = compile(File.read("#{ROOT}/strony/proba/glos.c")) do |path|
      assert_match(/PE32\+.*RISC-V/,Open3.capture2('file',path).first)
      out,status = Open3.capture2('llvm-readobj','--file-headers','--coff-exports','--coff-imports',path)
      assert status.success?
      %w[0x5064 0x20B draw pitch env.dll octave].each { |s| assert_includes out,s }
    end
    [EXE,bytes].each do |file|
      assert_equal 'MZ',file[0,2]
      assert_includes file[64,64],'2097'
      refute_match(%r{/home/|@},file.scan(/[[:print:]]{5,}/).join("\n"))
      image = PE.decode(file)
      assert_equal %w[draw pitch],image.exports.keys
      assert_equal({'env.dll'=>['octave']},image.imports)
    end
  end

  def test_kernel
    bytes = compile(<<~C)
      extern long WriteConsoleA(long,const char*,long,unsigned*,long);
      extern void ExitProcess(long);
      extern long echo__plus(long,long);
      long run(long x) {
        unsigned n = 0;
        WriteConsoleA(0,"Halo!",5,&n,0);
        ExitProcess(echo__plus(x,n));
        return -1;
      }
    C
    BACKENDS.each do |native|
      error = assert_raises(RuntimeError) { Programs::Instance.new(bytes,native:) }
      assert_includes error.message,'echo.dll!plus'
      console = Object.new
      def console.log(s) = @text = s
      instance = Programs::Instance.new(bytes,{echo: {plus: ->(x,y) { x+y }}},native:,console:)
      assert_equal 17,instance.exports.run(12)
      assert_equal 'Halo!',console.instance_variable_get(:@text)
      assert_equal -25,instance.exports.run(-30)
    end
  end

  def test_pamiec
    bytes = compile('static long values[4]; long *buf(void){return values;} long sum(void){return values[0]+values[1];}')
    BACKENDS.each do |native|
      x = Programs::Instance.new(bytes,native:)
      p = x.exports.buf
      assert_equal 0,x.exports.sum
      m = x.memory
      m.write_i64(p,-21)
      m.write_u64(p+8,32)
      assert_equal 11,x.exports.sum
      assert_equal -21,m.i64(p)
      m.write_f32(p,0.25)
      assert_equal 0.25,m.f32(p)
      m.write(p,[1,2,3,4])
      assert_equal 0x04030201,m.u32(p)
      assert_raises(RuntimeError) { m.read(-1,1) }
      assert_raises(RuntimeError) { m.write(m.size-1,'xx') }
      assert_raises(RuntimeError) { m.read(1<<64,1) }
      assert_raises(RuntimeError) { x.exports.sum(*[0]*9) }
    end
  end

  def test_importy_i_piksele
    BACKENDS.each do |native|
      broken = true
      x = Programs::Instance.new(EXE,{octave: ->(a) { raise 'próba' if broken; 60+a }},native:)
      assert_equal 'próba',assert_raises(RuntimeError) { x.exports.pitch(9) }.message
      broken = false
      assert_equal 62,x.exports.pitch(9)
      pixels = x.memory.read(x.exports.draw(62),48*9).bytes
      assert_equal 48,pixels.count(6)
      assert pixels.all? { |v| (0..6).cover?(v) }
    end
  end

  def test_uszkodzenia
    random = Random.new(123)
    600.times do
      file = EXE.dup
      random.rand(1..6).times do
        pos = random.rand(file.size)
        file.setbyte(pos,file.getbyte(pos)^random.rand(1..255))
      end
      begin
        image = PE.decode(file)
      rescue RuntimeError
        next
      end
      # Poprawny nagłówek nie oznacza poprawnego kodu. Krótki budżet na próbkę.
      BACKENDS.each do |native|
        mem = RV64::Memory.new(0x20000,native:)
        image.sections.each { |rva,data| mem.write(PE::BASE+rva,data) }
        r = Array.new(32,0)+[PE::BASE+image.exports.values.first,500]
        r[1],r[2] = 4,mem.size
        begin
          mem.execute(r)
        rescue RuntimeError => e
          assert_includes RV64::ERRORS,e.message
        end
      end
    end
    [0,1,127,512,1023,1024,EXE.size-1].each do |n|
      assert_raises(RuntimeError) { PE.decode(EXE.byteslice(0,n)) }
    end
    [0,128,132,152,264,272,400,404,408,412].each do |i|
      bad = EXE.dup
      bad[i,4] = "\xff".b*4
      assert_raises(RuntimeError) { PE.decode(bad) }
    end
    assert_raises(RuntimeError) { PE.decode('x'*(PE::MAX+1)) }
  end

  def test_pulapki
    BACKENDS.each do |native|
      mem = RV64::Memory.new(8192,native:)
      {0x6f=>RV64::LIMIT,0xffffffff=>RV64::BAD,0x73=>RV64::BAD,
       0x00100073=>RV64::BAD,0x00053003=>RV64::BOUNDS,0x00053023=>RV64::BOUNDS,
       0x00050067=>RV64::BOUNDS,0x0200101b=>RV64::BAD}.each do |word,error|
        mem.write_u32(4096,word)
        r = Array.new(32,0)+[4096,50]
        r[10] = RV64::MASK
        assert_equal error,assert_raises(RuntimeError) { mem.execute(r) }.message
      end
    end
  end

  def test_grupy_bez_qemu
    BACKENDS.each do |native|
      mem = RV64::Memory.new(8192,native:)
      # x10 op x11 -> x12; skok powrotny przez x1.
      run = lambda do |word,a,b|
        mem.write(4096,[word,0x8067].pack('V2'))
        r = Array.new(32,0)+[4096,2]
        r[1],r[10],r[11] = 4,a & RV64::MASK,b & RV64::MASK
        mem.execute(r)
        r[12]
      end
      mask = RV64::MASK
      {0x33=>[1,mask-3,1,0,mask-2,mask>>2,mask,2],
       0x2000033=>[mask-1,mask,mask,1,0,mask>>1,mask,1],
       0x3b=>[1,mask-3,nil,nil,nil,0x3fffffff],
       0x200003b=>[mask-1,nil,nil,nil,0,0x7fffffff,mask,1]}.each do |base,answers|
        answers.each_with_index do |answer,f|
          next unless answer
          assert_equal answer,run.call(base | 0xb50600 | f<<12,-1,2)
        end
      end
      assert_equal 1<<63,run.call(0x02b54633,1<<63,-1)
      assert_equal mask,run.call(0x02b54633,123,0)
      assert_equal 123,run.call(0x02b56633,123,0)
      assert_equal mask,run.call(0x40b55633,-1,63)
      assert_equal 0xffffffff80000000,run.call(0x80000637,0,0)
      assert_equal 8192,run.call(0x1617,0,0)
      assert_equal mask,run.call(0xfff50613,0,0)
      assert_equal 0xffffffff80000000,run.call(0x0015061b,0x7fffffff,0)
      # addi a0,-1; bne a0,zero,-4; jal a2,+8; pułapka; sd a0,0(sp); ld a3,0(sp); ret
      mem.write(4096,[0xfff50513,0xfe051ee3,0x0080066f,0,0x00013023,0x00013683,0x8067].pack('V*'))
      mem.write_u64(7000,mask)
      r = Array.new(32,0)+[4096,10]
      r[1],r[2],r[10] = 4,7000,3
      mem.execute(r)
      assert_equal [0,4108,0,0,0],[r[10],r[12],r[13],mem.u64(7000),r[33]]
    end
  end

  def test_bwrap
    skip 'Brak przestrzeni nazw bwrap' unless system('bwrap','--unshare-all','--ro-bind','/usr','/usr',
      '--symlink','usr/lib','/lib64','--symlink','usr/lib','/lib','--','/usr/bin/true',err: File::NULL)
    Dir.mktmpdir do |dir|
      cmd = %w[bwrap --unshare-all --clearenv --ro-bind /usr /usr --symlink usr/lib /lib64
               --symlink usr/lib /lib --dev /dev --proc /proc --setenv LANG C.UTF-8]
      %w[rdzen strony].each { |s| cmd += ['--ro-bind',"#{ROOT}/#{s}","/projekt/#{s}"] }
      cmd += ['--ro-bind',RV64::LIB,'/rv.so','--setenv','INTRANET_RV64','/rv.so'] if RV64::NATIVE
      cmd += ['--bind',dir,'/test','--setenv','INTRANET_DANE','/test','--remount-ro','/','--chdir','/projekt']
      out,err,status = Open3.capture3(*cmd,'--','/usr/bin/ruby','-r./rdzen/exe','-e',<<~'RUBY')
        abort if File.writable?('rdzen') || ENV.key?('INTRANET_RV64') && !RV64::NATIVE
        x = Programs::Instance.new(File.binread('strony/proba/glos.exe'),{octave: ->(a){a+60}})
        abort unless x.exports.pitch(10) == 63 && x.memory.u8(x.exports.draw(63)) == 6
      RUBY
      assert status.success?,out+err
    end
  end
end
