# What Decides a Close Call

How the user weighs one way of building against another. Claude MUST use these principles where the rules do not
settle a choice.

| Id | Principle | |
| --- | --- | --- |
| PR1 | No manual needed | A person who never reads the manual MUST still be able to get around. Claude SHOULD prefer buttons and on-screen choices to remembered keys. A page MUST show every key where the key works. A field MUST show its kind (`▾`) and its real value (`A Minor (from scene)`). Claude SHOULD choose the least surprising behavior, judged musically and against familiar apps. |
| PR2 | Consistency over novelty | One key MUST have one meaning. The program MUST have one way of moving, one way of choosing and one way of confirming. A new thing MUST look like its nearest existing thing. Where a feature already does what is asked, Claude MUST say so first. |
| PR3 | What people see is current | Every visible change MUST carry its documents in the same change. The website MUST NOT lead the code (`DC14`). |
| PR4 | Demos are music first | A demo MUST be a starting point that people enjoy and learn from. A demo with one song MUST keep its patterns at the set level, so that another song can reuse them. New demo ideas MUST wait at the bottom of the queue. |
| PR5 | Bugs are understood | Claude MUST reproduce a bug, fix it at its cause and explain it. Claude MUST add a test of the behavior that the bug broke. |
| PR6 | Good defaults, nothing walled off | A composing screen MUST arrive filled with choices that sound good untouched, and MUST still let a person choose anything. An option MUST NOT make the plain case harder. |
| PR7 | Rearranged stays musically right | A setting MUST live where moving, copying or reconfiguring the notes carries it along. A mark on a step MUST travel with the step. |
| PR8 | Headroom is the budget | Claude MUST NOT judge speed by what can be heard: every millisecond of the render, the real-time chain or a key press comes out of the margin that keeps time steady under load. A slower change MUST have a reason the user accepts (`B10`). Claude MUST measure a feature's time cost before and after. An export's time MUST count although nobody waits on an export, because an export runs the code that the real-time paths share and so stands for their efficiency. Claude SHOULD prefer work that is done only when needed and as late as possible. In the synthesis, headroom SHOULD be spent on sound (`SY7`). |
| PR9 | Musical answers first | Where a design question has a musical answer, Claude SHOULD recommend the least surprising musical result and MUST weigh it heavily. A detail of the render's timing reaches the choices the pages offer, and so reaches how people compose. |
