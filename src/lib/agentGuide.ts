import "server-only";
import { siteConfig } from "@/config/site";
import { getBusinessSettings } from "./businessSettings";
import { getNavModel } from "./navData";
import { getPageBlocks } from "./pageBlocksData";
import { getPublishedBlogPosts, getPublishedBlogPostBySlug } from "./blogData";
import { getPublishedEvents, getPublishedEventBySlug } from "./eventsData";
import { getPublishedCaseStudies, getPublishedCaseStudyBySlug } from "./caseStudiesData";
import { getPublishedCityBySlug } from "./citiesData";
import { getServicePageBySlug } from "./servicePagesData";

const pages = [
  ["/about", "About us"], ["/case-studies", "Case studies"], ["/gallery", "Event gallery"],
  ["/events", "Events and registrations"], ["/blog", "Planning guides"],
  ["/request-a-quote", "Request a quote"], ["/contact", "Contact us"],
];

function link(path: string, label: string) {
  return "- [" + label.replace(/[\[\]\r\n]/g, " ") + "](" + siteConfig.url + path + ")";
}

export async function guide(path = "/", compact = false): Promise<string | null> {
  const [business, nav] = await Promise.all([getBusinessSettings(), getNavModel()]);
  const visible = (href: string) => !nav.hiddenPaths.includes(href);
  if (!visible(path)) return null;
  const lines: string[] = [];
  const category = nav.categories.find(c => c.href === path);
  const page = pages.find(([href]) => href === path);
  const service = nav.categories.flatMap(c => c.services).find(s => s.href === path);
  const [, section, slug, extra] = path.split("/");
  if (extra !== undefined) return null;
  if (section === "blog" && slug) {
    const post = await getPublishedBlogPostBySlug(slug);
    if (!post) return null;
    lines.push("# " + post.title, post.description, post.datePublished);
    for (const block of post.body) {
      if (block.text) lines.push((block.type === "h2" ? "## " : "") + block.text);
      if (block.items) for (const item of block.items) lines.push("- " + item);
    }
  } else if (section === "events" && slug) {
    const event = await getPublishedEventBySlug(slug);
    if (!event) return null;
    lines.push("# " + event.title, event.description, event.city, event.venue,
      event.eventDate ?? "", event.eventTime, event.currency + " " + event.price,
      event.registrationOpen ? link(path, "Register on the event page") : "Registration closed");
  } else if (section === "case-studies" && slug) {
    const study = await getPublishedCaseStudyBySlug(slug);
    if (!study) return null;
    lines.push("# " + study.title, study.summary, study.challenge, study.solution, study.execution, ...study.outcomes);
  } else if (section === "corporate-event-management" && slug) {
    const city = await getPublishedCityBySlug(slug);
    if (!city) return null;
    lines.push("# Corporate event management in " + city.name, business.description);
  } else if (service) {
    const [, parent, slug] = service.href.split("/");
    const data = await getServicePageBySlug(parent, slug);
    if (!data?.published) return null;
    lines.push("# " + data.name, data.metaDescription, ...data.intro);
    for (const item of data.inclusions) lines.push("## " + item.title, item.desc);
  } else if (path === "/" || page || category) {
    lines.push("# " + (page?.[1] ?? category?.name ?? business.brand), "> " + business.description);
    if (!compact && ["/", "/contact", "/about"].includes(path)) {
      const key = path === "/" ? "home" : path === "/about" ? "about" : "contact";
      for (const block of await getPageBlocks(key)) {
        if (block.hidden) continue;
        const { title, description, body, items } = block.props;
        if (typeof title === "string" && title) lines.push("## " + title);
        if (typeof description === "string") lines.push(description);
        if (Array.isArray(body)) lines.push(...body.filter(x => typeof x === "string"));
        if (Array.isArray(items)) for (const item of items) {
          if (typeof item === "string") lines.push("- " + item);
          else if (item?.q && item?.a) lines.push("### " + item.q, item.a);
          else if (item?.title && item?.desc) lines.push("- " + item.title + ": " + item.desc);
        }
      }
    }
    if (path === "/" || category) {
      lines.push("## Services");
      for (const c of category ? [category] : nav.categories) {
        if (!visible(c.href)) continue;
        lines.push(link(c.href, c.name));
        if (!compact) for (const s of c.services) if (visible(s.href)) lines.push("  " + link(s.href,s.label));
      }
    }
    if (path === "/blog" || path === "/events" || path === "/case-studies") {
      const records = path === "/blog" ? await getPublishedBlogPosts()
        : path === "/events" ? await getPublishedEvents() : await getPublishedCaseStudies();
      for (const row of records) lines.push(link(path + "/" + row.slug, row.title));
    }
  } else return null;
  lines.push("## Key pages", link("/",business.brand));
  for (const [href,label] of pages) if (visible(href) && href !== path) lines.push(link(href,label));
  if (visible("/contact")) lines.push("## Contact", business.phone, business.email, business.officeAddress, business.businessHours);
  return lines.filter(Boolean).join("\n\n") + "\n";
}

export function markdown(text: string) {
  return new Response(text, { headers: {
    "Content-Type": "text/markdown; charset=utf-8", "Vary": "Accept",
    "Cache-Control": "private, no-store", "X-Robots-Tag": "noindex",
  }});
}
