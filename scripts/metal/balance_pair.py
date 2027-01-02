"""Add the same ownership accounting to the game worker in the private FFI copy."""
from collect import change, command
from suite import demand


def instrument(source):
    before = '''    let gpu = run(cmd, input)?;
    eprintln!("Metal device={gpu} job={job} rows={rows} width={width}");
    Ok(())'''
    after = '''    super::balance::start(cmd);
    let gpu = run(cmd, input)?;
    eprintln!("Metal device={gpu} job={job} rows={rows} width={width}");
    super::balance::finish(false)?;
    Ok(())'''
    change(source, before, after)


def build(root, out, worker, server):
    import delivery
    # trace_balance.build has already instrumented all shared Metal calls and
    # built the full guard. Only the second entry still needs a start/finish.
    instrument(root / 'crates/driver/src/device/metal/play.rs')
    command(root, 'cargo', 'build', '--target-dir', 'target', '--release', '--frozen',
            '--jobs', '1', '-p', 'hermeneutic-driver', '--bin', 'hc-play')
    target = root / 'target/release'
    expected = (out / 'manifest.json').read_bytes()
    sources = list((target / 'build').rglob('manifest.json'))
    demand(sources and all(s.read_bytes() == expected for s in sources), 'balance build manifest')
    lines = delivery.inspect(target, worker, target / 'hc-play', server)
    with (out / 'identities.txt').open('a') as stream:
        for line in lines:
            print(line, file=stream)
