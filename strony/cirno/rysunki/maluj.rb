# Zamienia rysunki na napisy S7, żeby strona niczego nie malowała przy wejściu.
#
#   ruby strony/cirno/rysunki/maluj.rb
#
# `duszki.txt`: wiersz `paleta`, potem nazwa i siatka cyfr; kropka to dziura.
S7 = [*'A'..'Z',*'a'..'w']
def pack(px) = px.each_slice(2).map { |a,b| S7[a*7+b.to_i] }.join

@pictures = {}
palette = name = nil
File.foreach(File.join(__dir__,'duszki.txt'),chomp: true) do |line|
  if line.start_with?('paleta ') then palette = line.split.drop(1)
  elsif line.match?(/\A[a-z]/) then @pictures[name = line] = {'palette'=>palette,'rows'=>[]}
  else @pictures[name]['rows'] << line.tr('.','0').chars.map(&:to_i)
  end
end
@pictures.transform_values! { |p| {'w'=>p['rows'][0].size,'h'=>p['rows'].size,'palette'=>p['palette'],'pixels'=>pack(p['rows'].flatten)} }

# ── Tło z kostek: przejścia barw z rastra Bayera ───────────────────────────────────
BAYER = [0,32,8,40,2,34,10,42,48,16,56,24,50,18,58,26,12,44,4,36,14,46,6,38,60,28,52,20,62,30,54,22,
         3,35,11,43,1,33,9,41,51,19,59,27,49,17,57,25,15,47,7,39,13,45,5,37,63,31,55,23,61,29,53,21]
def grain(x,y) = (BAYER[(y & 7)*8+(x & 7)]+0.5)/64
def shade(level,x,y) = (level.floor+(level % 1 > grain(x,y) ? 1 : 0)).clamp(0,6)
W = 344

def far
  ridges = [[5,38,7,0.041,17.0],[6,50,5,0.027,13.0]].map do |color,top,wave,pace,deep|
    [color,deep,Array.new(W) { |x| top+wave*Math.sin(x*pace+color)+wave*0.6*Math.sin(x*pace*2.7)+1.5*Math.sin(x*0.5) }]
  end
  Array.new(64) do |y|
    Array.new(W) do |x|
      sun = Math.hypot(x-238,y-21)
      color = sun < 9.6 ? 4 : shade((y/50.0).clamp(0,1)**0.8*3.8+[1-(sun-9)/26,0].max*1.5,x,y).clamp(0,4)
      ridges.each { |own,deep,ridge| color = grain(x,y) < (y-ridge[x])/deep ? 4 : own if y >= ridge[x] }
      color
    end
  end
end

def ice
  rows = Array.new(108) do |y|
    Array.new(W) do |x|
      if y < 52
        # Tafla: bliżej brzegu ciemniej, smugi światła pod słońcem.
        glare = [1-(x-238).abs/(14.0+y*0.9),0].max*(0.8+0.5*Math.sin(y*1.7))
        shade(0.7+y/27.0+0.45*Math.sin(x*0.03+y*0.16)-glare*1.6,x,y).clamp(0,3)
      elsif y < 54 then 0
      elsif y < 88 then shade(2.1+(y-54)/19.0+0.3*Math.sin(x*0.06+y*0.11),x,y).clamp(2,4)
      elsif y < 90 then (x*3+y) % 7 < 5 ? 4 : 5
      else shade(4.7+(y-88)/12.0+0.35*Math.sin(x*0.05+y*0.2),x,y).clamp(4,6)
      end
    end
  end
  rng = Random.new(9)
  # Rysy po łyżwach, do których nikt się nie przyznaje.
  26.times do
    x,y,long,slope = rng.rand(W),4+rng.rand(46),6+rng.rand(26),rng.rand(-0.35..0.35)
    long.times { |i| yy = (y+i*slope).round; rows[yy][x+i] = i % 5 == 4 ? 3 : 0 if yy.between?(1,51) && x+i < W }
  end
  # Szczeliny i bąble w bloku lodu.
  18.times do
    x,y = rng.rand(W),56+rng.rand(10)
    (6+rng.rand(16)).times { x += rng.rand(-1..1); y += 1; rows[y][x] = 1 if y < 87 && x.between?(0,W-1) }
  end
  70.times { rows[58+rng.rand(28)][rng.rand(W)] = 1 }
  rows
end
{'far'=>[far,%w[#7fb0e2 #9cc6ec #b9dbf4 #d3e9f8 #eef7fc #a3c0da #84a6c8]],
 'ice'=>[ice,%w[#ffffff #e4f4fc #c5e6f7 #9fd1ee #69a8dc #34689f #1c3a70]]}.each do |id,(rows,colors)|
  @pictures[id] = {'w'=>W,'h'=>rows.size,'palette'=>colors,'pixels'=>pack(rows.flatten)}
end

text = @pictures.map do |id,p|
  "  '#{id}'=>{'w'=>#{p['w']},'h'=>#{p['h']},'palette'=>%w[#{p['palette'].join(' ')}],\n    'pixels'=>'#{p['pixels']}'}"
end
File.write(ARGV[0] || File.join(__dir__,'..','obrazki.rb'),"# Zrobione przez rysunki/maluj.rb, nie poprawiaj ręcznie.\n@sprites = {\n#{text.join(",\n")}\n}\n")
