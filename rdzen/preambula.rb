require_relative 'dom'

# Osobne, bierne drzewo. Nie tworzymy Window ani wiązania Ruby dla preambuły.
class Preamble
  LIMIT = 2048
  TAGS = %w[body div section h1 h2 h3 p span b i s small ul ol li table tr th td img
            hr br code pre blockquote progress #text].freeze

  def self.load(item,read)
    raise 'brak pliku YAML' unless item['preamble'].is_a?(String)
    data = {'yaml'=>read.call(item['preamble']),
            'style'=>item['preamble_style'] ? read.call(item['preamble_style']) : '',
            'until'=>item.fetch('preamble_until','content')}
    new(data)
    raise 'dokument przekracza 2 KB' if YAML.safe_dump({'preamble'=>data}).bytesize + "...\n".bytesize > LIMIT
    data
  rescue SystemCallError
    raise 'nie można odczytać pliku'
  rescue Psych::Exception
    raise 'niepoprawny YAML'
  end

  attr_reader :root,:style,:mode
  def initialize(data)
    yaml,@style,@mode = data.fetch_values('yaml','style','until')
    raise 'przekroczono limit 2 KB' if yaml.bytesize+style.bytesize > LIMIT
    raise 'niepoprawny UTF-8' unless yaml.valid_encoding? && style.valid_encoding?
    raise 'preamble_until wymaga content lub load' unless %w[content load].include?(mode)
    parts = yaml_docs(yaml)
    raise 'pusta preambuła' if parts.empty?
    parts.each { |n| validate(n) }
    @uid = 0
    body = parts.first.is_a?(Hash) && parts.first['tag'] == 'body' ? parts.shift : {'tag'=>'body'}
    @root = Node.build(self,body)
    root.append(*parts)
    raise 'pusta preambuła' if root.children.empty?
  end

  def next_id = @uid += 1
  def changed(*) = nil

  def validate(node,depth = 0)
    raise 'zbyt głębokie drzewo' if depth > 32
    return unless node.is_a?(Hash) || node.is_a?(Array)
    raise 'oczekiwano mapy węzła' unless node.is_a?(Hash)
    raise "niedozwolony znacznik #{node['tag']}" unless TAGS.include?(node['tag'])
    node.each do |key,value|
      if !key.is_a?(String) || key.start_with?('on_') || %w[href exe script src].include?(key.downcase)
        raise "niedozwolone pole #{key}"
      end
      if key == 'children'
        raise 'children wymaga listy' unless value.is_a?(Array)
        value.each { |child| validate(child,depth+1) }
      elsif value.is_a?(Hash) || (value.is_a?(Array) && key != 'palette')
        raise "niepoprawna wartość #{key}"
      end
    end
  end
end
