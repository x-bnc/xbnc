//! A /list of a large network does not disconnect a slow client.

mod common;
use common::*;
use std::time::Duration;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_huge_list_leaves_lines_out_instead_of_dropping_the_client() {
    let mut h = Harness::start_with_limits("client_queue = 64").await;
    let (mut c, _) = Client::login(h.addr, "alice/fake").await;
    c.send("LIST").await;
    h.ircd.expect("LIST").await;
    // The network answers with far more channels than the client reads.
    // Long topics: more than the operating system's socket buffers hold.
    const CHANNELS: usize = 80_000;
    let topic = "a channel about something ".repeat(16);
    h.ircd.send(":irc.fake 321 alice Channel :Users Name");
    for i in 0..CHANNELS {
        h.ircd
            .send(&format!(":irc.fake 322 alice #chan{i} 3 :{topic}"));
    }
    h.ircd.send(":irc.fake 323 alice :End of /LIST");
    // The client is busy for a while, then reads everything.
    tokio::time::sleep(Duration::from_secs(8)).await;
    let mut got = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    loop {
        let l = tokio::time::timeout_at(deadline, c.lines.next_line())
            .await
            .expect("the end of the list arrives")
            .unwrap()
            .expect("still connected");
        let end = l.contains(" 323 ");
        got.push(l);
        if end {
            break;
        }
    }
    let shown = got.iter().filter(|l| l.contains(" 322 ")).count();
    assert!(shown > 0 && shown < CHANNELS, "shown {shown}");
    assert!(
        got.iter()
            .any(|l| l.contains("channels of the list were left out")),
        "the client is told some were left out"
    );
    // Still connected: the session goes on.
    c.send("PRIVMSG #test :still here").await;
    h.ircd.expect("PRIVMSG #test :still here").await;
}
