require 'minitest/autorun'
require 'tmpdir'
require_relative '../rdzen/rdzen'

class PodgladPdu < Minitest::Test
  def test_koperta_w_pauzie
    Dir.mktmpdir do |dir|
      client = Client.new(Core.new(dir))
      client.handle(t: 'hello',app: 'tracer')
      client.handle(t: 'set_mode',mode: 'sim')
      messages = -> { client.out.lines.map { |line| JSON.parse(line.delete_prefix('--- ')) } }
      client.handle(t: 'ping',from: 'pc1',to: 'pc2')
      n = messages.call.find { |m| m['t'] == 'flights' }.dig('list',0,'id')
      client.handle(t: 'pdu',n:)
      assert_includes messages.call.last.fetch('summary'),'W drodze'
      assert_empty client.net.pdus
      100.times do
        client.handle(t: 'step')
        break if client.net.pdus.key?(n)
      end
      client.handle(t: 'pdu',n:)
      refute_includes messages.call.last.fetch('summary'),'W drodze'
    end
  end
end
