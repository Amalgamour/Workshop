# WHC VPS setup prep (nothing is bought yet)

Written by Prima, Mon Nov 30, 2026, about 3:51 PM EST.

Matthew (t719u–t722u, 3:41–3:49 PM EST) chose to **prep for** a [WHC self-managed VPS 2G](https://whc.ca/self-managed-virtual-private-servers/) (about **C$18.99/mo**, CAD billing, Canadian vendor). He will talk with his wife and set up hosting himself later this week. A local home server may come later. DigitalOcean Toronto stays the fallback.

**Nothing is bought yet. Do not sign up, buy, or contact anyone from this page.** No SSH keys are generated in this pass.

Vendor details below were read from WHC pages on 2026-11-30, about 3:50 PM EST. Confirm each one at checkout. Anything not on those pages is marked **UNKNOWN**.

---

## 1. What to pick at checkout

When he is ready, in his existing [whc.ca](https://whc.ca) Client Area:

1. **Plan:** Self-Managed VPS, size **2G** — 2 CPU, 2 GB memory, 25 GB SSD, 1 Gbps, unlimited bandwidth as listed. Advertised **C$18.99/mo**. The same card also shows **C$22.99** (ESTIMATE: a regular or monthly rate). Confirm the billed amount and term at checkout, in CAD.
2. **Image:** **OS only**, **Ubuntu**. Prefer **Ubuntu 24.04 LTS** if the list shows it; otherwise the closest Ubuntu they offer. The public page names "Ubuntu" but **not a version** — that is UNKNOWN until checkout. Do **not** pick the one-click n8n, OpenClaw, or CyberPanel images. We want a clean OS for our own Rust program.
3. **Region:** **Toronto** if the checkout offers a region. If it does not, pick **Montreal**. WHC's n8n VPS FAQ (same VPS family) names Montreal, Toronto, or Vancouver as Canadian datacenters ([source](https://whc.ca/self-hosted-n8n/)). Shared hosting also lets you pick those three ([WHC, 9 Apr 2025](https://whc.ca/blog/choose-your-hosting-region-in-canada/)). Whether this exact OS-only 2G cart shows the same picker is **UNKNOWN** until checkout. If only "Canada" appears, take a note and we can ask support after purchase, not before.
4. **External Backups** (JetBackup): if the cart offers this add-on, add the **smallest size that covers the 25 GB disk**. WHC says VPS customers are responsible for their own backups, and recommends about 20% more backup space than you plan to use, with a default 14-day daily retention ([VPS page](https://whc.ca/self-managed-virtual-private-servers/); [AUP §5(b)](https://whc.ca/legal/aup/)). The add-on **price is UNKNOWN** until the cart shows it. This is a second layer. We still set up our own hourly off-host copy after the machine is up. If the add-on is unclear or costly, he can skip it at checkout and we will still do the hourly copy.
5. **SSH login:** if checkout lets him paste a **public SSH key**, prefer that. **Do not generate keys in this pass**; Prima will help with keys after purchase, in a later step. If first access is a root password in the welcome email or Client Area, he **keeps that password there**. He never pastes a password or a private key in chat.
6. **Leave off, unless he wants them:** extra dedicated IPs (one IP is enough); paid Server Management upgrades (ProActive or Advanced). We do not need cPanel for this clock.
7. Confirm the bill is in **CAD**.

---

## 2. What to hand Prima after purchase

Once the VPS exists, send only these, in chat or a note:

- The server **IP address**
- The **hostname** WHC assigned, if any (their docs use a form like `cloudXXXXXX.mywhc.ca`)
- The **region** that was actually provisioned (Toronto, Montreal, or other)
- The **Ubuntu version** that was actually installed
- The **SSH port** shown in the welcome email or Client Area
- Which **domain or subdomain** to point at the server (for HTTPS later)

**Never send a password, a private key, or a screenshot that shows one.** The Client Area and the welcome email stay with him.

WHC's help page for Cloud and Dedicated servers says SSH uses port **2243**, not the usual 22, and that the port must be given every time ([help article, 25 Aug 2026](https://help.whc.ca/en/articles/803269-how-do-i-connect-to-my-hosting-account-with-ssh-shell-access)). First login as `root` uses the password from the welcome email. **Confirm the port from his own welcome mail** — do not assume 22.

---

## 3. Prima's setup checklist (after he has bought it, not now)

This is the work Prima does on the new machine. It is a checklist, not a run. Nothing here is done in this pass.

1. Log in with the port he confirmed. Add a **non-root sudo user**. Put SSH **key** login on that user (keys are made in that later pass, not today). Then turn off password login, once key login is proven.
2. **Firewall:** allow HTTPS (**443**) and the **actual SSH port** (likely **2243** on a WHC cloud server; confirm). Do not assume port 22. Do not leave the rest of the machine open.
3. Install **Caddy** (or the same idea) for TLS certificates on the domain or subdomain he named.
4. Install the sign-in **Rust binary** and a **systemd** unit that starts it on boot and after a crash.
5. Put the clock's store in **SQLite WAL** on the local disk. Each accepted write hits disk before the reply.
6. **Hourly off-host backup** of the SQLite file (and a second folder on the box). The WHC External Backup add-on, if he bought it, is a second layer, not the only copy. After a restore, the board must say what is missing.
7. **No GitHub write key on the host** (Q6). The service may make outbound HTTPS reads to GitHub to match a filed return. A lead pulls any redacted git export from a machine that already has access.
8. Later, on the same box: the shop board, wf tools, and a repo mirror, as he wanted a VPS that can do more. Not part of first setup.

A local home server is a later idea, when it makes more sense. DigitalOcean Toronto remains the fallback if the WHC order cannot go through.

---

## 4. UNKNOWN (confirm at checkout or from the welcome mail)

- The exact billed price and term (C$18.99 vs C$22.99 on the plan card).
- Whether Ubuntu **24.04 LTS** is in the OS list, or only a different Ubuntu.
- Whether the OS-only 2G cart shows a **Toronto / Montreal / Vancouver** region picker.
- The External Backups add-on **price** and the smallest size they sell.
- Whether checkout accepts a **public SSH key**, or first login is password-only.
- The SSH **port** on a new self-managed 2G (WHC's Cloud/Dedicated help page says 2243).
