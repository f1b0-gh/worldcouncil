//! Exercise the built, offline Astrok page and its real WASI worker via WebDriver.
use serde_json::{Value, json};
use std::{
    net::TcpListener,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

struct Browser {
    driver: Child,
    url: String,
}

impl Drop for Browser {
    fn drop(&mut self) {
        if self.url.contains("/session/") {
            let _ = Command::new("curl")
                .args([
                    "--noproxy",
                    "*",
                    "-s",
                    "-m",
                    "10",
                    "-X",
                    "DELETE",
                    &self.url,
                ])
                .stdout(Stdio::null())
                .status();
        }
        let _ = self.driver.kill();
        let _ = self.driver.wait();
    }
}

impl Browser {
    fn post(&self, path: &str, data: Value) -> Value {
        let out = Command::new("curl")
            .args([
                "--noproxy",
                "*",
                "-sS",
                "-m",
                "60",
                "-H",
                "Content-Type: application/json",
                "--data",
                &data.to_string(),
                &format!("{}{path}", self.url),
            ])
            .output()
            .expect("curl is required for WebDriver");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(reply["value"]["error"].is_null(), "{reply}");
        reply["value"].clone()
    }
    fn start() -> Self {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let driver = Command::new("chromedriver")
            .arg(format!("--port={port}"))
            .spawn()
            .expect("chromedriver must match local Chrome");
        let mut b = Self {
            driver,
            url: format!("http://127.0.0.1:{port}"),
        };
        let deadline = Instant::now() + Duration::from_secs(20);
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(
                Instant::now() < deadline && b.driver.try_wait().unwrap().is_none(),
                "driver failed to start"
            );
            sleep(Duration::from_millis(100));
        }
        let session=b.post("/session", json!({"capabilities":{"alwaysMatch":{"browserName":"chrome","goog:chromeOptions":{
            "args":["--headless=new","--disable-dev-shm-usage","--window-size=1280,920","--disable-background-networking","--no-first-run"]
        }}}}));
        b.url.push_str(&format!(
            "/session/{}",
            session["sessionId"].as_str().unwrap()
        ));
        b
    }
    fn script(&self, script: &str) -> Value {
        self.post("/execute/sync",json!({"script":format!("const el=id=>document.getElementById(id); {script}"),"args":[]}))
    }
    fn expect(&self, condition: &str) {
        let until = Instant::now() + Duration::from_secs(30);
        let check = format!("return !document.querySelector('main').inert && !!({condition})");
        while self.script(&check) != true {
            assert!(Instant::now()<until,"timed out waiting for {condition} — {:?}",self.script("return [el('status').textContent,el('saving').textContent,el('period').textContent]"));
            sleep(Duration::from_millis(100));
        }
    }
    fn click(&self, id: &str) {
        let element = self.post(
            "/element",
            json!({"using":"css selector","value":format!("#{id}")}),
        );
        let handle = element["element-6066-11e4-a52e-4f735466cecf"]
            .as_str()
            .unwrap();
        self.post(&format!("/element/{handle}/click"), json!({}));
        self.expect("el('status').hidden");
    }
}

#[test]
#[ignore = "build dist first, then run with Chrome, chromedriver and curl"]
fn play_compare_reload_and_finish() {
    let b = Browser::start();
    let path = std::fs::canonicalize("dist/world/index.html").unwrap();
    b.post("/url", json!({"url":format!("file://{}",path.display())}));
    b.expect("el('status').hidden && !el('predict').hidden && el('period').textContent.startsWith('2025')");
    b.click("reveal");
    b.expect("!el('challenge').hidden && el('supplyRows').rows.length===12");
    b.click("side0");
    b.click("shipmentYear");
    b.expect("el('year').value==='2064'");
    b.script("el('firstGap').value=2089;el('reserve').value=294;el('shipment').value=34");
    b.click("checkAnswer");
    b.expect("el('feedback').textContent.startsWith('Correct')");
    b.click("tryBasin");
    b.expect(
        "!el('renewalBrief').hidden && el('board').hidden && el('portExpiry').textContent==='2060'",
    );
    b.click("restoreField");
    b.expect("el('year').value==='2079' && el('region').value==='1' && el('basinReading').textContent.includes('664 kt short') && el('orderResult').hidden");
    b.click("inspectFood");
    b.expect("document.activeElement===el('pairLedger')");
    b.click("inspectService");
    b.click("side0");
    b.expect("el('year').value==='2060' && el('basinReading').textContent.includes('needs met')");
    b.click("windFirst");
    b.expect("!el('orderResult').hidden && el('food').textContent==='664 kt'");
    b.click("reorder");
    b.click("portFirst");
    b.expect("el('food').textContent==='0 kt' && el('basinRows').textContent.includes('155')");
    b.script("el('seasonStudy').open=true");
    b.expect("el('seasonStudy').innerText.includes('305')");
    b.script("el('debrief').open=true;el('reflection').value='Keep the field';window.originalClick=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){window.noteFile=this.download;fetch(this.href).then(r=>r.json()).then(data=>window.notes=data)}");
    b.click("saveNotes");
    b.expect("window.noteFile==='worldcouncil-playtest.json' && window.notes?.firstExplanation.grain===294 && window.notes.firstProject==='restoreField' && window.notes.firstOrder==='windFirst' && window.notes.basinAttempts===2 && window.notes.reflection==='Keep the field'");
    b.script("HTMLAnchorElement.prototype.click=window.originalClick");
    b.click("exitStudy");
    b.expect("el('edition').textContent==='World v2' && !el('plan').hidden");
    b.expect("!localStorage.getItem('worldcouncil.world')");
    b.click("trade");
    b.expect("el('policyCost').textContent.includes('Selected cost 1') && !el('projects').textContent.includes('Caretaker')");
    b.click("sufficiency");
    b.expect("el('policyCost').textContent.includes('Selected cost 3')");
    b.click("sufficiency");
    b.click("trade");
    b.script("el('project0').value='canals';el('project0').dispatchEvent(new Event('change',{bubbles:true}))");
    b.expect(
        "JSON.parse(localStorage.getItem('worldcouncil.world'))?.draft.projects[0]==='canals'",
    );
    b.script("el('year').value=2049;el('region').value=2;window.beforeStudy=localStorage.getItem('worldcouncil.world')");
    b.click("basinLesson");
    b.click("renewPort");
    b.expect("el('food').textContent==='0 kt' && el('side0').ariaPressed==='true'");
    b.click("portFirst");
    b.click("retryBasin");
    b.click("exitStudy");
    b.expect("el('year').value==='2049' && el('region').value==='2' && el('project0').value==='canals' && window.beforeStudy===localStorage.getItem('worldcouncil.world')");
    b.post("/refresh", json!({}));
    b.expect("el('project0')?.value==='canals' && el('predict').hidden");
    b.click("pass");
    b.expect("el('projects').textContent.includes('Caretaker') && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===1");
    b.post("/refresh", json!({}));
    b.expect("el('period').textContent.startsWith('2030') && el('project1').options[1].disabled");
    b.click("pin");
    b.click("undo");
    b.click("exitStudy");
    b.expect("el('period').textContent.startsWith('2030')");
    b.click("undo");
    b.expect("el('period').textContent.startsWith('2025') && el('project0').value==='canals'");
    for _ in 0..15 {
        b.click("pass");
    }
    b.expect("el('pass').hidden && el('period').textContent.startsWith('2100') && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===15");
    b.post(
        "/url",
        json!({"url":format!("file://{}?test=direct#basin",path.display())}),
    );
    b.expect("!el('renewalBrief').hidden && el('predict').hidden && el('edition').textContent==='World v2'");
    b.click("exitStudy");
    b.expect("!location.hash && el('renewalBrief').hidden && el('studyBar').hidden");
    b.script("localStorage.setItem('worldcouncil.world',JSON.stringify({campaign:{pathway:'wrong',plans:[]}}))");
    b.post("/refresh", json!({}));
    b.expect("!el('discard').hidden && el('period').textContent.startsWith('2025') && localStorage.getItem('worldcouncil.world').includes('wrong')");
}
