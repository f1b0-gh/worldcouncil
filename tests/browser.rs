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
    b.post("/goog/cdp/execute",json!({"cmd":"Emulation.setDeviceMetricsOverride","params":{"width":390,"height":845,"deviceScaleFactor":1,"mobile":true}}));
    b.expect("document.documentElement.scrollWidth<=390");
    b.click("reveal");
    b.expect("!el('portVote').hidden && el('renewOffer').innerText.includes('2080') && el('heldEffect').hidden && el('board').hidden");
    b.click("expireFreight");
    b.expect("el('year').value==='2075' && el('region').value==='1' && el('edition').innerText==='World v2'");
    b.expect("!el('challenge').hidden && el('supplyRows').rows.length===12 && el('pairedTotals').hidden && !el('pairedTotals').textContent && el('councilBrief').hidden");
    b.expect("document.documentElement.scrollWidth<=390 && el('challenge').getBoundingClientRect().top < document.querySelector('.map').getBoundingClientRect().top");
    b.expect("!el('numbers').open && el('firstGap').closest('details')===el('numbers')");
    b.click("sourceDelta");
    b.expect("el('sourceFeedback').textContent.startsWith('Try again')");
    b.click("sourceHighlands");
    b.expect("el('sourceFeedback').textContent.startsWith('Correct') && !el('numbers').open");
    b.script("el('numbers').open=true");
    b.click("droughtYear");
    b.expect("el('dock1').style.display==='none' && el('year').value==='2080'");
    b.click("side0");
    b.expect("el('dock1').style.display!=='none' && el('year').value==='2080'");
    b.click("shipmentYear");
    b.expect("el('year').value==='2081'");
    b.script("el('firstGap').value=2086;el('highlands').value=1015;el('delta').value=797");
    b.click("checkAnswer");
    b.expect("el('feedback').textContent.startsWith('Correct') && el('pairedTotals').innerText.includes('2086')");
    b.click("tryBasin");
    b.expect(
        "!el('renewalBrief').hidden && el('board').hidden && el('portExpiry').textContent==='2060'",
    );
    b.click("restoreField");
    b.expect("el('year').value==='2055' && el('basinFindings').hidden && el('pairedTotals').hidden && el('orderChoice').hidden && !el('basinReading').textContent");
    b.click("nextYear");
    b.expect(
        "el('year').value==='2056' && el('parcels').querySelectorAll('.restoring').length===1",
    );
    b.click("prevYear");
    b.script("el('basinYear').value=2060");
    b.click("checkBasin");
    b.expect("!el('findGap').hidden && el('year').value==='2060' && el('yearFeedback').textContent && el('dock1').style.display==='none'");
    b.script("el('termStrip').querySelectorAll('button')[10].click()");
    b.expect("el('year').value==='2075' && el('parcels').querySelectorAll('.habitat').length===6");
    b.script("el('basinYear').value=2079");
    b.click("checkBasin");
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
    b.expect("window.noteFile==='worldcouncil-playtest.json' && window.notes?.firstSource.source==='delta' && window.notes.firstExplanation.highlands===1015 && window.notes.portVote==='build' && window.notes.portRenewal==='expire' && window.notes.firstGapGuess===2060 && window.notes.gapAttempts===2 && !window.notes.revealedYear && window.notes.firstProject==='restoreField' && window.notes.firstOrder==='windFirst' && window.notes.basinAttempts===2 && window.notes.reflection==='Keep the field'");
    b.script("HTMLAnchorElement.prototype.click=window.originalClick");
    b.click("exitStudy");
    b.expect("el('edition').textContent==='World v2' && !el('plan').hidden");
    b.expect("document.documentElement.scrollWidth<=390 && el('plan').getBoundingClientRect().top < document.querySelector('.map').getBoundingClientRect().top");
    b.post(
        "/goog/cdp/execute",
        json!({"cmd":"Emulation.clearDeviceMetricsOverride","params":{}}),
    );
    b.expect("!localStorage.getItem('worldcouncil.world') && !el('councilBrief').hidden && el('reviewTerm').disabled && el('delegate1').innerText.includes('5,154')");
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
    b.click("exploreToggle");
    b.click("basinLesson");
    b.click("renewPort");
    b.expect("!el('findGap').hidden && el('year').value==='2055'");
    b.click("showBasin");
    b.expect("el('food').textContent==='0 kt' && el('side0').ariaPressed==='true'");
    b.click("portFirst");
    b.click("retryBasin");
    b.click("exitStudy");
    b.expect("el('year').value==='2049' && el('region').value==='2' && el('project0').value==='canals' && window.beforeStudy===localStorage.getItem('worldcouncil.world')");
    b.script("el('campaignNotes').open=true;window.notes=null;HTMLAnchorElement.prototype.click=function(){fetch(this.href).then(r=>r.json()).then(data=>window.notes=data)}");
    b.click("saveCampaignNotes");
    b.expect("window.notes?.actions.map(a=>a.action).join(',')==='preview,preview,preview,preview,preview' && window.notes.actions[0].plan.trade && window.notes.revealedYear");
    b.post("/refresh", json!({}));
    b.expect("el('project0')?.value==='canals' && el('predict').hidden");
    b.click("pass");
    b.expect("el('projects').textContent.includes('Caretaker') && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===1");
    b.expect("el('termTitle').textContent.includes('Adopted') && el('delegate1').innerText.includes('Caretaker')");
    b.click("previewTerm");
    b.expect("el('delegate1').innerText.includes('resumes in 2035')");
    b.click("reviewTerm");
    b.expect("el('termTitle').textContent.includes('2025')");
    b.click("undo");
    b.click("pass");
    b.script("el('campaignNotes').open=true;window.notes=null;HTMLAnchorElement.prototype.click=function(){fetch(this.href).then(r=>r.json()).then(data=>window.notes=data)}");
    b.click("saveCampaignNotes");
    b.expect("window.notes?.actions.map(a=>a.action).join(',')==='adopt,undo,adopt' && window.notes.actions[0].basin.caretaker && window.notes.actions[0].year===2025 && !window.notes.revealedYear && !window.notes.firstProject && window.notes.omittedActions===0 && !localStorage.getItem('worldcouncil.world').includes('actions')");
    b.post("/refresh", json!({}));
    b.expect("el('period').textContent.startsWith('2030') && el('project1').options[1].disabled");
    b.click("pin");
    b.click("undo");
    b.click("exitStudy");
    b.expect("el('period').textContent.startsWith('2030')");
    b.click("undo");
    b.expect("el('period').textContent.startsWith('2025') && el('project0').value==='canals'");
    for _ in 0..14 {
        b.click("pass");
    }
    b.expect("!el('inheritance').hidden && el('legacyStatus').textContent.includes('Draft')");
    b.click("pass");
    b.expect(
        "el('legacyStatus').textContent.includes('Final') && el('legacyGrid').children.length===3",
    );
    b.click("showLegacy");
    b.expect("document.activeElement===el('inheritance')");
    let file = serde_json::to_string(include_str!("../examples/early-restoration.json")).unwrap();
    b.script(&format!("const transfer=new DataTransfer();transfer.items.add(new File([{file}],'trial.json'));el('file').files=transfer.files;const confirmSave=window.confirm;window.confirm=()=>true;el('file').dispatchEvent(new Event('change'));window.restoreConfirmation=confirmSave"));
    b.expect("el('legacyGrid').innerText.includes('Support 50/100') && el('legacyGrid').innerText.includes('5 years old · due 2125') && el('legacyGrid').innerText.includes('8,000 km²')");
    b.script("window.confirm=window.restoreConfirmation");
    b.expect("el('pass').hidden && el('previewTerm').hidden && el('termTitle').textContent.includes('2095') && el('period').textContent.startsWith('2100') && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===15");
    b.post(
        "/url",
        json!({"url":format!("file://{}?test=direct#basin",path.display())}),
    );
    b.expect("!el('renewalBrief').hidden && el('predict').hidden && el('edition').textContent==='World v2'");
    b.click("exitStudy");
    b.expect("!location.hash && el('renewalBrief').hidden && el('studyBar').hidden");
    b.post(
        "/url",
        json!({"url":format!("file://{}?test=guest#playtest",path.display())}),
    );
    b.expect("!el('pilot').hidden && !el('predict').hidden && el('period').textContent.startsWith('2025')");
    b.click("skipGuess");
    b.expect("!el('heldEffect').hidden && el('heldEffect').innerText.includes('2079')");
    b.click("renewFreight");
    b.expect("el('tryBasin').hidden && el('pairedTotals').hidden");
    b.click("exitStudy");
    b.click("trade");
    b.click("trade");
    b.click("pass");
    b.expect("el('period').textContent.startsWith('2030') && el('project1').options[1].disabled");
    b.click("pass");
    b.expect("el('pilotStep').innerText.includes('3 / 3') && !el('project1').options[1].disabled");
    b.click("exploreToggle");
    b.click("basinLesson");
    b.click("restoreField");
    b.click("showBasin");
    b.click("portFirst");
    b.expect("el('pilotStep').innerText.includes('weather') && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===15");
    b.post(
        "/url",
        json!({"url":format!("file://{}?test=resume",path.display())}),
    );
    b.expect("el('period').textContent.startsWith('2100') && el('pilot').hidden");
    b.post(
        "/url",
        json!({"url":format!("file://{}?edition=v3",path.display())}),
    );
    b.expect("el('edition').textContent==='World v3' && el('period').textContent.startsWith('2025') && el('project0').textContent.includes('reserves 20 GL/year')");
    b.script("el('project0').value='restore';el('project0').dispatchEvent(new Event('change',{bubbles:true}))");
    b.expect("el('balance').textContent.includes('20 of 20 GL') && JSON.parse(localStorage.getItem('worldcouncil.world.v3'))?.draft.projects[0]==='restore'");
    b.post("/refresh", json!({}));
    b.expect("el('project0').value==='restore' && el('waterRule').innerText.includes('100 GL')");
    b.click("exploreToggle");
    b.click("basinLesson");
    b.click("restoreField");
    b.click("showBasin");
    b.click("portFirst");
    b.expect("el('year').value==='2099' && el('basinReading').textContent.includes('43 kt short')");
    b.script("el('seasonStudy').open=true");
    b.expect("el('seasonStudy').innerText.includes('140') && el('seasonsV2').hidden");
    b.click("exitStudy");
    b.expect("el('project0').value==='restore' && JSON.parse(localStorage.getItem('worldcouncil.world')).campaign.plans.length===15");
    b.post(
        "/url",
        json!({"url":format!("file://{}?test=back",path.display())}),
    );
    b.expect("el('edition').textContent==='World v2' && el('period').textContent.startsWith('2100') && el('verdictSummary').innerText.includes('of 3 regions')");
    b.script("localStorage.setItem('worldcouncil.world',JSON.stringify({campaign:{pathway:'wrong',plans:[]}}))");
    b.post("/refresh", json!({}));
    b.expect("!el('discard').hidden && el('period').textContent.startsWith('2025') && localStorage.getItem('worldcouncil.world').includes('wrong')");
}
