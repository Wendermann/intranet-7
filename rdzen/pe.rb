# Profil intranetu: stała baza, bez relokacji, tylko nazwane funkcje.
module PE
  BASE = 0x10000
  IAT = 0x1000
  TEXT = 0x3000
  RAM = 2 << 20
  MAX = 1 << 20
  HEADER = 1024
  NAME = /\A[A-Za-z_]\w{0,95}\z/
  Image = Data.define(:sections,:exports,:imports)
  extend self

  def align(n,step = 4096) = (n+step-1) & -step
  def check(ok)
    raise 'Uszkodzony lub nieobsługiwany PE32+ RISCV64' unless ok
  end

  def dos
    # push cs; pop ds; mov dx,14; drukuj DS:DX; zakończ
    header = [0x5a4d,128,1,0,4,0,65535,0,256,0,0,0,64].pack('v*')
    stub = "\x0e\x1f\xba\x0e\x00\xb4\x09\xcd\x21\xb8\x01\x4c\xcd\x21".b
    (header.ljust(60,"\0")+[128].pack('V')+stub+"Windows na RISC-V? Prosze czekac do 2097.\r\n$").ljust(128,"\0")
  end

  def export_table(rva,exports)
    n = exports.size
    names = exports.keys.sort
    check(n.between?(1,512) && names.all? { |k| NAME.match?(k) })
    table = rva+40
    strings = table+10*n
    pool = "intranet.exe\0".b
    pointers = names.map do |name|
      pos = strings+pool.bytesize
      pool << name << "\0"
      pos
    end
    [0,0,0,strings,1,n,n,table,table+4*n,table+8*n].pack('V*') +
      exports.values_at(*names).pack('V*') + pointers.pack('V*') + (0...n).to_a.pack('v*') + pool
  end

  # Te same pozycje wykorzystuje linker ELF do zbudowania trampolin.
  def slots(imports)
    offset = 0
    imports.each do |dll,names|
      names.each do |name|
        yield dll,name,offset
        offset += 8
      end
      offset += 8
    end
    offset
  end

  def import_table(imports)
    size = slots(imports) {}
    check(size <= 1024)
    descriptors = 20*(imports.size+1)
    pool = ''.b
    thunks = ''.b
    entries = ''.b
    start = IAT+size*2+descriptors
    imports.each do |dll,names|
      check(/\A\w{1,64}\.dll\z/.match?(dll) && !names.empty?)
      addr = IAT+thunks.size
      entries << [addr+size,0,0,start+pool.size,addr].pack('V*')
      pool << dll << "\0"
      names.each do |name|
        check(NAME.match?(name))
        pool << "\0" if pool.size.odd?
        thunks << [start+pool.size].pack('Q<')
        pool << "\0\0" << name << "\0"
      end
      thunks << "\0"*8
    end
    data = thunks*2+entries+"\0"*20+pool
    check(data.size <= TEXT-IAT)
    [data,size,descriptors]
  end

  def encode(text,data,exports,imports)
    check(text.size.positive? && text.size%4 == 0 && !data.empty?)
    check(exports.values.all? { |v| v%4 == 0 && v.between?(TEXT,TEXT+text.size-4) })
    idata,iat,n = import_table(imports)
    drva = align(TEXT+text.size)
    erva = align(drva+data.size)
    edata = export_table(erva,exports)
    length = align(erva+edata.size)
    check(length <= MAX)
    sections = [['.idata',IAT,idata,0xc0000040],['.text',TEXT,text,0x60000020],
                ['.data',drva,data,0xc0000040],['.edata',erva,edata,0x40000040]]
    payload = ''.b
    headers = sections.map do |name,rva,bytes,flags|
      raw = align(bytes.size,512)
      offset = HEADER+payload.size
      payload << bytes.ljust(raw,"\0")
      [name,bytes.size,rva,raw,offset,0,0,0,flags].pack('a8V8')
    end.join
    code = align(text.size,512)
    pe = dos+"PE\0\0"+[0x5064,4,0,0,0,240,0x23].pack('vvVVVvv')
    pe << [0x20b,code,payload.size-code,0,exports.values.min,TEXT,BASE,4096,512,
           6,0,6,0,length,HEADER,0,3,0x100,262144,4096,65536,4096,0,16].pack('V6Q<V9vvQ<4V2')
    dirs = Array.new(32,0)
    dirs[0,2] = [erva,edata.size]
    unless imports.empty?
      dirs[2,2] = [IAT+2*iat,n]
      dirs[24,2] = [IAT,iat]
    end
    (pe+dirs.pack('V*')+headers).ljust(HEADER,"\0")+payload
  end

  # Czytamy tylko ograniczone tabele. Ponowne kodowanie sprawdza też wszystkie
  # redundantne pola, wyrównania, nieprzecinanie sekcji i zakończenia list.
  def decode(file)
    check(file.bytesize.between?(HEADER,MAX))
    sections = 4.times.map do |i|
      size,rva,raw,offset = file.unpack('@'+(400+i*40).to_s+'V4')
      check(size <= raw && offset+raw <= file.size)
      [rva,file.byteslice(offset,size)]
    end
    (ir,ib),(_,text),(_,data),(er,eb) = sections
    read = lambda do |s,i,fmt = 'V'|
      check(i >= 0 && i < s.size)
      s.unpack1(fmt,offset: i) || check(false)
    end
    string = lambda do |s,i|
      check(i >= 0 && i < s.size)
      s.byteslice(i,97).split("\0",2).first || check(false)
    end
    count,funcs,names = eb.unpack('@24V3')
    check(count && count.between?(1,512))
    exports = count.times.to_h do |i|
      name = string.call(eb,read.call(eb,names-er+i*4)-er)
      [name,read.call(eb,funcs-er+i*4)]
    end
    imports = {}
    dir = file.unpack1('@272V')
    if dir != 0
      pos = dir-ir
      total = 0
      until (lookup = read.call(ib,pos)).zero?
        dll = string.call(ib,read.call(ib,pos+12)-ir)
        list = imports[dll] = []
        until (hint = read.call(ib,lookup-ir,'Q<')).zero?
          check((total += 1) <= 128)
          list << string.call(ib,hint-ir+2)
          lookup += 8
        end
        check(!list.empty?)
        pos += 20
      end
    end
    check(encode(text,data,exports,imports) == file)
    Image.new(sections,exports,imports)
  end
end
