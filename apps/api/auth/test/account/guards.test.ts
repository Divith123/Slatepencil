import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
  refuseEmailChangeForParent,
  refuseWhileFounder,
  whyNotChangeEmail,
  whyNotClose,
} from "../../src/guards/account-guards.js";
import { isOwnPicture, pictureFolder, publicUrlOf } from "../../src/guards/pictures.js";
import { whyNotUpdate } from "../../src/guards/update-guard.js";
import { startCluster, type Cluster } from "../support/postgres.js";
import { inOrder } from "../support/wait.js";

describe("why an account cannot be closed", () => {
  it("can be when it founded nothing", () => {
    expect(whyNotClose([])).toBeNull();
  });

  it("cannot be while it founded an institution, and names it", () => {
    expect(whyNotClose(["Greenfield Public School"])).toMatch(/founded Greenfield Public School/);
    expect(whyNotClose(["Greenfield Public School"])).toMatch(/Delete the institution first/);
  });

  it("names every one when it founded several, in a sentence", () => {
    const said = whyNotClose(["Oak Coaching", "Pine Skills", "Elm School"]);
    expect(said).toMatch(/Oak Coaching, Pine Skills and Elm School/);
    expect(said).toMatch(/Delete those institutions first/);
  });

  it("names two without a stray comma", () => {
    expect(whyNotClose(["A", "B"])).toMatch(/founded A and B,/);
  });
});

describe("why an email address cannot be changed", () => {
  it("can be for staff and founders", () => {
    expect(whyNotChangeEmail(0)).toBeNull();
  });

  it("cannot be for a parent anywhere, and says what to do", () => {
    for (const count of [1, 2, 5]) expect(whyNotChangeEmail(count)).toMatch(/Ask the office/);
  });
});

const files = (key: string) => `https://files.example/bucket/${key}`;
const mine = (url: string) => isOwnPicture(url, "u1", files);

describe("whether an address is this person's picture", () => {
  it("is named for the person", () => {
    expect(pictureFolder("u1")).toBe("users/u1/avatar");
  });

  it("is when it is a file in their own folder", () => {
    expect(mine(files("users/u1/avatar/6f1c-aa.png"))).toBe(true);
    expect(mine(files("users/u1/avatar/x.webp"))).toBe(true);
    expect(mine(files("users/u1/avatar/x.jpg"))).toBe(true);
  });

  it("is not when it is in another person's folder, even one that begins the same", () => {
    expect(mine(files("users/u2/avatar/a.png"))).toBe(false);
    expect(mine(files("users/u10/avatar/a.png"))).toBe(false);
    expect(mine("https://files.example/bucket/users/u1/avatar-evil/a.png")).toBe(false);
  });

  it("is not when it is on another site, or another scheme", () => {
    expect(mine("https://evil.example/bucket/users/u1/avatar/a.png")).toBe(false);
    expect(mine("http://files.example/bucket/users/u1/avatar/a.png")).toBe(false);
    expect(mine("javascript:alert(1)")).toBe(false);
    expect(mine("data:image/png;base64,AAAA")).toBe(false);
  });

  it("is not when the path climbs out of the folder, or carries a query or a second level", () => {
    const folder = files("users/u1/avatar");
    expect(mine(`${folder}/../../u2/avatar/a.png`)).toBe(false);
    expect(mine(`${folder}/a.png?x=1`)).toBe(false);
    expect(mine(`${folder}/sub/a.png`)).toBe(false);
    expect(mine(`${folder}/a.svg`)).toBe(false);
    expect(mine(`${folder}/`)).toBe(false);
  });
});

describe("the address a stored file is read from", () => {
  it("is the project address for Supabase storage", () => {
    expect(
      publicUrlOf(
        { endpoint: "https://abc.storage.supabase.co/storage/v1/s3", bucket: "b" },
        "k/x.png",
      ),
    ).toBe("https://abc.supabase.co/storage/v1/object/public/b/k/x.png");
  });

  it("is the endpoint itself for any other S3-compatible store", () => {
    expect(publicUrlOf({ endpoint: "https://files.example", bucket: "b" }, "k/x.png")).toBe(
      "https://files.example/b/k/x.png",
    );
  });
});

const ours = (url: string) => url.startsWith("https://files.example/users/");

describe("an update to the account", () => {
  it("may change the name, the picture and the theme", () => {
    expect(whyNotUpdate({ name: "Asha Rao" }, ours)).toBeNull();
    expect(whyNotUpdate({ image: "https://files.example/users/u1/avatar/a.png" }, ours)).toBeNull();
    expect(whyNotUpdate({ theme: "dark" }, ours)).toBeNull();
    expect(whyNotUpdate({ name: "A B", image: null, theme: "system" }, ours)).toBeNull();
    expect(whyNotUpdate({ image: null }, ours)).toBeNull();
  });

  it("refuses a name that is empty, symbols only, or very long", () => {
    expect(whyNotUpdate({ name: "" }, ours)).toMatch(/Give your name/);
    expect(whyNotUpdate({ name: "###" }, ours)).toMatch(/at least one letter/);
    expect(whyNotUpdate({ name: "x".repeat(81) }, ours)).toMatch(/under 80/);
    expect(whyNotUpdate({ name: 5 }, ours)).toMatch(/Give your name/);
  });

  it("refuses a picture that is a link somewhere else, a data URL, or not text", () => {
    for (const bad of [
      "http://tracker.example/pixel.gif",
      "https://evil.example/users/u1/a.png",
      `data:image/png;base64,${"A".repeat(1000)}`,
      "javascript:alert(1)",
      "",
      42,
      {},
    ]) {
      expect(whyNotUpdate({ image: bad }, ours)).toMatch(/not accepted/);
    }
  });

  it("refuses a theme that is not one of the three", () => {
    for (const bad of ["Dark", "auto", "", null, 1, "constructor"]) {
      expect(whyNotUpdate({ theme: bad }, ours)).toMatch(/light, dark or the same as your device/);
    }
  });

  it("says nothing about fields it was not given", () => {
    expect(whyNotUpdate({}, ours)).toBeNull();
    expect(whyNotUpdate({ somethingElse: 1 }, ours)).toBeNull();
  });
});

describe("the guards that read application tables, against a real database", () => {
  let cluster: Cluster;

  beforeAll(async () => {
    cluster = await startCluster();
    const { sql } = cluster;
    await inOrder(
      ["founder", "none", "parent", "staff", "twice"],
      (id) =>
        sql`insert into "user" (id, name, email) values (${id}, ${id}, ${`${id}@example.test`})`,
    );
    await sql`insert into workspace (id, user_id, name, created_at) values
      ('w-oak', 'founder', 'Oak Coaching', now() - interval '2 days'),
      ('w-pine', 'twice', 'Pine Skills', now() - interval '1 day'),
      ('w-elm', 'twice', 'Elm School', now() - interval '3 days')`;
    await sql`insert into workspace_member (id, workspace_id, user_id, role) values
      ('m1', 'w-oak', 'parent', 'guardian'),
      ('m2', 'w-pine', 'parent', 'guardian'),
      ('m3', 'w-oak', 'staff', 'teacher'),
      ('m4', 'w-oak', 'founder', 'owner')`;
  }, 120_000);

  afterAll(async () => {
    await cluster?.stop();
  }, 60_000);

  it("refuses to close an account that founded an institution, and says which", async () => {
    await expect(refuseWhileFounder(cluster.sql, "founder")).rejects.toMatchObject({
      statusCode: 403,
      body: { code: "ACCOUNT_FOUNDS_INSTITUTION", message: whyNotClose(["Oak Coaching"]) },
    });
  });

  it("names several institutions oldest first", async () => {
    await expect(refuseWhileFounder(cluster.sql, "twice")).rejects.toMatchObject({
      body: { message: whyNotClose(["Elm School", "Pine Skills"]) },
    });
  });

  it("lets an account that founded nothing close, even when it works in an institution", async () => {
    await refuseWhileFounder(cluster.sql, "none");
    await refuseWhileFounder(cluster.sql, "staff");
    await refuseWhileFounder(cluster.sql, "no-such-user");
  });

  it("refuses an email change for a parent in any institution", async () => {
    await expect(refuseEmailChangeForParent(cluster.sql, "parent")).rejects.toMatchObject({
      statusCode: 403,
      body: { code: "PARENT_EMAIL_FIXED", message: whyNotChangeEmail(2) },
    });
  });

  it("allows it for staff, founders and people with no membership", async () => {
    await refuseEmailChangeForParent(cluster.sql, "staff");
    await refuseEmailChangeForParent(cluster.sql, "founder");
    await refuseEmailChangeForParent(cluster.sql, "none");
  });
});
