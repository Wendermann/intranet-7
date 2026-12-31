class GniazdoTest < Minitest::Test
  def send_msg(**m) = @sock.puts('--- '+JSON.generate(m))
  def wait_for(type)
    Timeout.timeout(5) do
      loop do
        line = @sock.gets || raise('Gniazdo zamknięte')
        m = JSON.parse(line.delete_prefix('--- '),symbolize_names: true)
        raise m[:text] if m[:t] == 'toast'
        @button = m[:root][:c].find { |n| n[:id] == 'stuk' } if m[:t] == 'dom'
        return m if m[:t] == type && (!block_given? || yield(m))
      end
    end
  end

  def test_gniazdo
    Dir.mktmpdir do |dir|
      FileUtils.mkdir_p("#{dir}/bin")
      %w[rdzen strumien].each { |f| FileUtils.cp("bin/#{f}","#{dir}/bin") }
      %w[rdzen strony topologie].each { |f| File.symlink(File.expand_path(f),"#{dir}/#{f}") }
      data = "#{dir}/osobne"
      path = "#{data}/rdzen.sock"
      env = {'INTRANET_SOCK'=>nil,'INTRANET_DANE'=>data,'PATH'=>dir}
      stdin,stdout,err,process = Open3.popen3(env,RbConfig.ruby,'bin/rdzen',chdir: dir)
      begin
        assert_includes Timeout.timeout(5) { err.gets },'Brak izolacji'
        Timeout.timeout(5) do
          until File.socket?(path)
            raise err.read unless process.alive?
            sleep 0.02
          end
        end
        @sock = UNIXSocket.new(path)
        send_msg(t: 'hello',app: 'browser',device: 'pc1')
        id = wait_for('tabs')[:active]
        send_msg(t: 'navigate',tab: id,url: '> proba me izbi')
        wait_for('doc') { |m| m[:head].include?('load: true') }
        tab = wait_for('tabs')[:tabs].first
        assert_equal 'ok',tab[:secure]
        assert_operator tab[:bytes],:>,512
        wait_for('dom') { @button } unless @button
        send_msg(t: 'event',tab: id,node: @button[:u],type: 'click',detail: {x: 2,y: 4})
        sound = wait_for('notes') { |m| m[:title] == 'Echo: 1' }
        assert_equal [[0,0.65,'flet',60,1]],sound[:notes]
        assert_nil sound[:t0]
        changed = wait_for('dom') { |m| m.to_s.include?('Echo: 1') }
        assert_includes changed.to_s,'Stuknięcia: 1'
        send_msg(t: 'get_sources',tab: id)
        assert_includes wait_for('sources')[:ruby],'on_message'
        ['exit!', 'abort', 'exec("true")', 'fork {}', 'system("true")', '`true`',
         'Process.exit!', 'Kernel.abort', 'set_timeout(1) { exit! }'].each do |code|
          send_msg(t: 'eval',tab: id,code:)
          msg = wait_for('console') { |m| m[:level] == 'error' }
          assert_includes msg[:text],'Niedozwolona operacja procesu'
        end
        stdin2,stdout2,err2,stream = Open3.popen3(env,RbConfig.ruby,'bin/strumien','> proba me izbi','--sekundy','8',chdir: dir)
        out = +''
        begin
          Timeout.timeout(8) do
            until out.include?('Stuknij')
              chunk = stdout2.readpartial(4096)
              out << chunk
            end
          end
        ensure
          Process.kill('TERM',stream.pid) if stream.alive?
          stream.join(2)
          [stdin2,stdout2,err2].each(&:close)
        end
        assert_includes out,'Stuknij'
        @sock.close
        assert process.join(5),'Rdzeń nie zakończył się po rozłączeniu'
        assert process.value.success?,err.read
        refute File.exist?(path)
        assert File.file?("#{data}/stan.json")
        refute File.exist?("#{dir}/dane")
      ensure
        @sock&.close
        Process.kill('TERM',process.pid) if process.alive?
        process.join(2)
        [stdin,stdout,err].each(&:close)
      end
    end
  end
end
