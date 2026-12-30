require 'minitest/autorun'
require 'open3'
require 'tmpdir'
require 'timeout'
require_relative '../rdzen/exe'

class QemuTest < Minitest::Test
  BASE = 0x80000000
  CODE = PE::BASE+PE::TEXT
  BUFFER = 0x50000
  def setup
    skip 'Brak qemu-system-riscv64' unless system('qemu-system-riscv64','--version',out: File::NULL)
    @random = Random.new(0x5064)
  end

  def assemble(dir,source,*args)
    out,err,status = Open3.capture3('clang','--target=riscv64-none-elf','-march=rv64im_zicsr',
      '-mabi=lp64','-mno-relax','-nostdlib','-x','assembler','-',*args,stdin_data: source,chdir: dir)
    assert status.success?,out+err
  end

  # virt: zapisujemy x31 przez mscratch, zanim UART zajmie rejestry.
  # Identyczne bajty kodu i danych przesunięte w RAM o BASE.
  def reference(dir,start,state,data,size)
    load = (1..31).map { |i| "ld x#{i},#{8*i}(x31)" }.join("\n")
    save = (0..30).map { |i| "sd x#{i},#{8*i}(x31)" }.join("\n")
    assemble(dir,<<~ASM,'-fuse-ld=lld','-Wl,-Ttext=0x80000000','-o','test.elf')
      .globl _start
      _start:
        j init
      done:
        csrrw x31,mscratch,x31
        #{save}
        csrr t0,mscratch
        sd t0,248(x31)
        mv a0,x31
        li a1,256
        call dump
        li a0,#{BASE+data}
        li a1,#{size}
        call dump
        li t0,0x100000
        li t1,0x5555
        sw t1,0(t0)
      halt:
        j halt
      dump:
        li t0,0x10000000
      1:
        lbu t1,5(t0)
        andi t1,t1,32
        beqz t1,1b
        lbu t1,0(a0)
        sb t1,0(t0)
        addi a0,a0,1
        addi a1,a1,-1
        bnez a1,1b
        ret
      init:
        la x31,regs
        csrw mscratch,x31
        #{load}
        j entry
      .balign 8
      regs:
        .quad #{state.join(',')}
      .org 0x1000
        .incbin "ram"
      .set entry, _start+#{start}
    ASM
    cmd = %w[qemu-system-riscv64 -M virt -bios none -nographic -monitor none -serial stdio -kernel test.elf]
    Open3.popen3(*cmd,chdir: dir) do |input,out,err,wait|
      input.close
      begin
        bytes = Timeout.timeout(8) { out.binmode.read }
        assert wait.value.success?,err.read
        assert_equal 256+size,bytes.size
        [bytes.unpack('Q<32'),bytes.byteslice(256..)]
      ensure
        Process.kill('KILL',wait.pid) if wait.alive?
      end
    end
  end

  def compare(dir,start,regions,state,data,size,relocated)
    ram = "\0".b*regions.map { |pos,bytes| pos+bytes.size }.max
    regions.each { |pos,bytes| ram[pos,bytes.size] = bytes }
    high = ram.dup
    high_state = state.dup
    relocated.each { |i| high_state[i] += BASE }
    if regions.key?(0x1100)
      high[PE::BASE+PE::IAT,8] = [BASE+0x1100].pack('Q<')
    end
    File.binwrite("#{dir}/ram",high.byteslice(4096..))
    regs,bytes = reference(dir,start,high_state,data,size)
    [false,RV64::NATIVE].compact.each do |native|
      mem = RV64::Memory.new(PE::RAM,native:)
      mem.write(0,ram)
      r = state+[start,100_000]
      mem.execute(r)
      assert_equal 4,r[32]
      32.times do |i|
        # AUIPC, adresy bufora, stosu i powrotu są względne wobec RAM.
        expected = regs[i]
        expected -= BASE if expected.between?(BASE,BASE+PE::RAM) && r[i] < PE::RAM+1
        assert_equal expected,r[i],"x#{i}, #{native ? 'Rust' : 'Ruby'}"
      end
      assert_equal bytes,mem.read(data,size)
    end
  end

  def test_serie
    rr = %w[add sub sll slt sltu xor srl sra or and addw subw sllw srlw sraw
            mul mulh mulhsu mulhu div divu rem remu mulw divw divuw remw remuw]
    ri = %w[addi addiw slti sltiu xori ori andi slli srli srai slliw srliw sraiw]
    mem = %w[lb lbu lh lhu lw lwu ld sb sh sw sd]
    pool = rr+ri+mem
    Dir.mktmpdir do |dir|
      8.times do
        state = [0,4,BUFFER,1<<63,RV64::MASK]+Array.new(27) { @random.rand(1<<64) }
        instructions = ['lui x7,0x80000','auipc x8,0','fence','fence.i',
                        'div x9,x3,x4','rem x10,x3,x4','divuw x11,x3,x0']
        %w[beq bne blt bge bltu bgeu].each do |op|
          instructions << "#{op} x3,x0,1f\naddi x12,x12,1\n1:"
        end
        instructions << "jal x13,1f\naddi x12,x12,7\n1:"
        (pool+Array.new(400) { pool.sample(random: @random) }).each do |op|
          d = "x#{@random.rand(5..31)}"
          a,b = 2.times.map { "x#{([0]+(3..31).to_a).sample(random: @random)}" }
          # Nie propagujemy adresów zależnych od położenia maszyny.
          instructions << "li x8,0\nli x13,0" if instructions.last.start_with?('jal')
          if mem.include?(op)
            instructions << "#{op} #{d},#{8*@random.rand(32)}(sp)"
          elsif ri.include?(op)
            imm = op.match?(/^s[lr][al]/) ? @random.rand(op.end_with?('w') ? 32 : 64) : @random.rand(-2048..2047)
            instructions << "#{op} #{d},#{a},#{imm}"
          else
            instructions << "#{op} #{d},#{a},#{b}"
          end
        end
        assemble(dir,(instructions+['ret']).join("\n"),'-c','-o','random.o')
        assert system('llvm-objcopy','-O','binary','-j','.text','random.o','random',chdir: dir)
        compare(dir,CODE,{CODE=>File.binread("#{dir}/random"),BUFFER=>@random.bytes(256)},state,BUFFER,256,[1,2])
      end
    end
  end

  def test_program_strony
    image = PE.decode(File.binread(File.expand_path('../strony/proba/glos.exe',__dir__)))
    regions = image.sections.to_h { |rva,bytes| [PE::BASE+rva,bytes.dup] }
    regions[PE::BASE+PE::IAT][0,8] = [0x1100].pack('Q<')
    regions[0x1100] = [0x03c50513,0x8067].pack('V*') # octave: addi a0,a0,60; ret
    data = PE::BASE+image.sections[2].first
    Dir.mktmpdir do |dir|
      image.exports.each do |name,rva|
        state = Array.new(32,0)
        state[1],state[2],state[10] = 4,PE::RAM,name == 'draw' ? 65 : 17
        compare(dir,PE::BASE+rva,regions,state,data,regions[data].size,[1,2])
      end
    end
  end
end
