require_relative 'podstawy'

def yaml_docs(source)
  Psych.parse_stream(source).children.map do |doc|
    stream = Psych::Nodes::Stream.new
    stream.children << doc
    YAML.safe_load(stream.to_yaml)
  end
end

class Event
  attr_reader :target, :type, :detail, :default_prevented, :stopped, :immediate
  attr_accessor :current_target, :event_phase
  def initialize(target,type,detail)
    @target,@type,@detail = target,type,detail
  end
  def prevent_default = @default_prevented = true
  def stop_propagation = @stopped = true
  def stop_immediate_propagation = @immediate = @stopped = true
  %w[x y key value w h].each { |key| define_method(key) { detail[key] || detail[key.to_sym] } }
end

class Dataset
  def initialize(node) = @node = node
  def key(name) = 'data-'+name.to_s.gsub(/[A-Z]/) { |c| '-'+c.downcase }.tr('_','-')
  def [](name) = @node[key(name)]
  def []=(name,value)
    @node[key(name)] = value.to_s
  end
  def delete(name) = @node.remove_attribute(key(name))
  def method_missing(name,*args)
    return super if args.size > 1
    name.end_with?('=') ? self[name.to_s.chop] = args.first : self[name]
  end
  def respond_to_missing?(*args) = true
end

class ClassList
  include Enumerable
  def initialize(node) = @node = node
  def each(&block) = @node['class'].to_s.split.each(&block)
  def contains(name) = include?(name)
  def add(*names) = @node['class'] = (to_a | names).join(' ')
  def remove(*names) = @node['class'] = (to_a - names).join(' ')
  def toggle(name, force = !contains(name))
    force ? add(name) : remove(name)
    force
  end
end

class MutationObserver
  def initialize(&fn) = @fn = fn
  def observe(node, subtree: false, **opts)
    disconnect
    @view = node.view
    @view.observers[self] = [node,subtree,opts]
  end
  def disconnect = @view&.observers&.delete(self)
  def notify(records) = @fn.call(records,self)
end

class Node
  attr_reader :view, :uid, :tag, :children, :attributes, :class_list, :parent
  alias child_nodes children
  alias parent_node parent
  def initialize(view,tag,attrs = {},text = '')
    @view,@tag,@attributes,@text = view,tag,attrs.dup,text
    @attributes['href'] = view.absolute(@attributes['href']) if @attributes.key?('href')
    @uid,@children,@vr = view.next_id,[],0
    @listeners,@class_list = {},ClassList.new(self)
  end

  def self.build(view,data)
    return new(view,'#text',{},data.to_s) unless data.is_a?(Hash)
    tag = data.fetch('tag')
    attrs = data.reject { |k,_| %w[tag children text].include?(k) }
    node = new(view,tag,attrs,data['text'].to_s)
    if tag != '#text'
      node.append(data['text']) if data.key?('text')
      Array(data['children']).each { |c| node.append(build(view,c)) }
    end
    node
  end

  def changed(type = :attributes,key = nil) = view.changed(self,type,key)
  def [](key) = attributes[key.to_s]
  def []=(key,val)
    @vr += 1 if key.to_s == 'value'
    val = view.absolute(val) if key.to_s == 'href'
    attributes[key.to_s] = val
    changed(:attributes,key)
  end
  alias get_attribute []
  alias set_attribute []=
  # Parametry sceny nie wymagają ponownego przesyłania dzieci i obrazów.
  def patch(fields)
    fields.each do |name,value|
      key = name.to_s
      next if attributes.key?(key) && self[key] == value
      if key.start_with?('on_') || %w[id class value href pixels palette w h].include?(key)
        self[key] = value
      else
        attributes[key] = value
        view.changed(self,:attributes,key,fast: true)
      end
    end
    self
  end
  def has_attribute(key) = attributes.key?(key.to_s)
  def remove_attribute(key)
    attributes.delete(key.to_s)
    changed(:attributes,key)
  end
  %w[id value href class_name].each do |name|
    key = name == 'class_name' ? 'class' : name
    define_method(name) { self[key] }
    define_method(name+'=') { |v| self[key] = v }
  end
  def text_content = tag == '#text' ? @text : children.map(&:text_content).join
  def text_content=(value)
    if tag == '#text'
      @text = value.to_s
      changed(:character_data)
    else
      replace_children(value.to_s)
    end
  end
  alias inner_text text_content
  alias inner_text= text_content=
  def ancestors
    list = []
    p = parent
    while p
      list << p
      p = p.parent
    end
    list
  end
  def contains(node) = node == self || node.ancestors.include?(self)
  def first_child = children.first
  def last_child = children.last
  def next_sibling = parent && parent.children[parent.children.index(self)+1]
  def previous_sibling = parent && parent.first_child != self ? parent.children[parent.children.index(self)-1] : nil

  def insert_before(node,ref)
    node = Node.build(view,node) unless node.is_a?(Node)
    raise 'Cykl w drzewie' if node.contains(self)
    raise 'Obcy węzeł' if ref && ref.parent != self
    return node if ref == node
    node.remove
    node.instance_variable_set(:@parent,self)
    children.insert(ref ? children.index(ref) : children.size,node)
    changed(:child_list)
    node
  end
  def append_child(n) = insert_before(n,nil)
  def append(*nodes) = nodes.each { |n| append_child(n) }
  def prepend(*nodes) = nodes.reverse_each { |n| insert_before(n,first_child) }
  def before(*nodes) = nodes.each { |n| parent&.insert_before(n,self) }
  def after(*nodes) = nodes.reverse_each { |n| parent&.insert_before(n,next_sibling) }
  def remove_child(n)
    raise 'Obcy węzeł' unless children.delete(n)
    n.instance_variable_set(:@parent,nil)
    changed(:child_list)
    n
  end
  def remove = parent&.remove_child(self)
  def replace_with(*nodes)
    before(*nodes)
    remove
  end
  def replace_child(n,old)
    return old if n == old
    insert_before(n,old)
    remove_child(old)
  end
  def replace_children(*nodes)
    children.dup.each(&:remove)
    append(*nodes)
  end
  def clone_node(deep = false) = Node.build(view,deep ? data : data.reject { |k,_| k == 'children' })
  def data
    return {'tag'=>tag,'text'=>@text} if tag == '#text'
    attributes.merge('tag'=>tag,'children'=>children.map(&:data))
  end
  def inner_yaml = YAML.dump_stream(*children.map(&:data))
  def outer_yaml = YAML.dump(data)
  def inner_yaml=(str)
    replace_children(*yaml_docs(str))
  end
  def outer_yaml=(str)
    replace_with(*yaml_docs(str))
  end
  def insert_adjacent_yaml(position,yaml)
    nodes = yaml_docs(yaml)
    case position.to_s.downcase
    when 'beforebegin' then before(*nodes)
    when 'afterbegin' then prepend(*nodes)
    when 'beforeend' then append(*nodes)
    when 'afterend' then after(*nodes)
    else raise 'Nieznana pozycja wstawiania'
    end
  end
  def title = tag == 'document' ? view.title : self['title']
  def title=(text)
    tag == 'document' ? view.title = text : self['title'] = text
  end
  def hidden = view.hidden?
  def dataset = @dataset ||= Dataset.new(self)
  def descendants = children.flat_map { |c| [c]+c.descendants }
  def elements = children.reject { |n| n.tag == '#text' }
  def simple_match?(selector)
    return false if tag == '#text'
    parts = selector.scan(/(?:[.#]?[[:alnum:]_-]+|\*|\[[^\]]+\]|:(?:first-child|last-child|nth-child\(\d+\)|not\((?:[^()]|\([^()]*\))*\)))/u)
    return false if parts.empty? || parts.join != selector
    parts.all? do |part|
      case part[0]
      when '.' then class_list.contains(part[1..])
      when '#' then id == part[1..]
      when ':'
        case part
        when ':first-child' then parent&.elements&.first == self
        when ':last-child' then parent&.elements&.last == self
        when /\A:nth-child/ then parent && parent.elements.index(self) == part[11...-1].to_i-1
        else !matches(part[5...-1])
        end
      when '['
        key,val = part[1...-1].split('=',2)
        has_attribute(key) && (!val || self[key].to_s == val.delete('"\''))
      else part == '*' || part == tag
      end
    end
  end
  # Dopasowanie od prawej pozwala używać tych samych reguł w closest i query_selector.
  def matches(selector)
    selector.split(',').any? do |group|
      tokens = group.strip.scan(/(?:\[[^\]]*\]|\((?:[^()]|\([^()]*\))*\)|[^\s>+~(\[])+|[>+~]/)
      match_chain?(tokens)
    end
  end
  def match_chain?(tokens)
    return false if tokens.empty? || !simple_match?(tokens.last)
    return true if tokens.size == 1
    case tokens[-2]
    when '>' then parent && parent.match_chain?(tokens[0...-2])
    when '+','~'
      return false unless parent
      siblings = parent.elements.take_while { |n| n != self }
      siblings = siblings.last(1) if tokens[-2] == '+'
      siblings.any? { |s| s.match_chain?(tokens[0...-2]) }
    else ancestors.any? { |n| n.match_chain?(tokens[0...-1]) }
    end
  end
  def closest(s) = ([self]+ancestors).find { |n| n.matches(s) }
  def query_selector_all(selector) = descendants.select { |n| n.matches(selector) }
  def query_selector(s) = query_selector_all(s).first
  def get_element_by_id(id) = descendants.find { |n| n.id == id }
  def get_elements_by_class_name(names) = descendants.select { |n| (names.split-n.class_list.to_a).empty? }
  def get_elements_by_tag_name(name) = descendants.select { |n| n.tag != '#text' && (name == '*' || n.tag == name) }
  def create_element(tag) = Node.new(view,tag)
  def create_text_node(text) = Node.new(view,'#text',{},text.to_s)
  def body = query_selector('body')
  def focus = view.emit('focus',node: uid)
  def request_pointer_lock = view.lock_pointer(self)
  def pointer_lock_element = view.pointer_lock_element
  def exit_pointer_lock = view.lock_pointer(nil)
  def notes(t0,notes,title: '',hall: 0) = view.emit('notes',node: uid,t0:,notes:,title:,hall:)
  def mix(gains) = view.emit('mix',node: uid,gains: gains.is_a?(Hash) ? gains : {'*'=>gains})
  def on_click=(fn)
    remove_attribute('on_click') if has_attribute('on_click')
    remove_event_listener('click',@click) if @click
    @click = fn && add_event_listener('click',fn)
  end
  def on_click(&block)
    self.on_click = block if block
    @click
  end
  def add_event_listener(type,fn = nil,capture: false,once: false,&block)
    fn ||= block
    (@listeners[type.to_s] ||= []) << [capture,fn,once]
    changed
    fn
  end
  def remove_event_listener(type,fn)
    @listeners[type.to_s]&.delete_if { |_,f| f == fn }
    @listeners.delete(type.to_s) if @listeners[type.to_s]&.empty?
    changed
  end
  def public_target = self == view.events ? view.window : self
  def fire(event,capture)
    return if event.immediate
    event.current_target = public_target
    event.event_phase = event.target == public_target ? 2 : capture ? 1 : 3
    @listeners[event.type]&.dup&.each do |cap,fn,once|
      break if event.immediate
      next unless cap == capture
      remove_event_listener(event.type,fn) if once
      fn.arity.zero? ? fn.call : fn.call(event)
    end
    code = self['on_'+event.type]
    view.inline(code,event) if !capture && code && !event.immediate
  end
  def dispatch_event(type,detail = {})
    event = Event.new(public_target,type.to_s,detail)
    path = ancestors
    path << view.events if self == view.document || path.last == view.document
    path.reverse_each { |n| n.fire(event,true) unless event.stopped }
    unless event.stopped
      fire(event,true)
      fire(event,false)
      path.each { |n| n.fire(event,false) unless event.stopped }
    end
    link = closest('a')
    view.location.assign(link.href) if type == 'click' && link&.href && !event.default_prevented
    event
  ensure
    event.current_target = nil
    event.event_phase = 0
  end
  def click = dispatch_event('click')
  def wire
    return {u: uid,tag:,text: @text} if tag == '#text'
    a = attributes.reject { |k,_| k.start_with?('on_') || %w[id class].include?(k) }
    events = @listeners.keys | attributes.keys.grep(/\Aon_/).map { |k| k[3..] }
    {u: uid,tag:,id:,cls: class_list.to_a,a:,on: events,vr: @vr,c: children.map(&:wire)}.compact
  end
  def get_context(*) = @canvas ||= Canvas.new(self)
  alias canvas get_context
end

class Canvas
  COLORS = %w[#080818 #ed4545 #ffab23 #fff476 #42cc89 #548bff #fffaff]
  attr_accessor :palette
  attr_reader :pixels, :width, :height
  def initialize(node)
    @node,@palette = node,COLORS.dup
    @width,@height = Integer(node['w'] || 100),Integer(node['h'] || 100)
    @pixels = Array.new(width*height,0)
  end
  def pixel(x,y,color)
    pixels[y*width+x] = color % 7 if x.between?(0,width-1) && y.between?(0,height-1)
  end
  def clear(color = 0) = pixels.fill(color%7)
  def present
    px = pixels.each_slice(2).map { |a,b| 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvw'[a*7+b.to_i] }.join
    @node.view.emit('frame',node: @node.uid,w: width,h: height,px:,palette:)
  end
end
