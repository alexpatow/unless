import { rule, decide, observe, save, read, preview, call } from "./calls";

const offer = "https://techcrunch.com/2010/07/05/ubercab-takes-the-hassle-out-of-booking-a-car-service/";
const nights = "https://www.uber.com/us/en/newsroom/uber-means-business/";
const record = "https://www.uber.com/us/en/newsroom/ubers-broadening-horizons/";
const low = "https://www.uber.com/us/en/newsroom/same-class-less-cash-uber-sf-lowers-prices-2/";
const ny = "https://www.uber.com/us/en/blog/three-septembers-of-uberx-in-new-york-city/";
const survey =
  "https://tsrc.berkeley.edu/sites/default/files/publications/ridesourcingwhitepaper_nov2014update.pdf#page=14";
const filing = "https://www.sec.gov/Archives/edgar/data/1543151/000119312519103850/d647752ds1.htm";

// Shared by the historical notebook and the committee exercise.
export const reports2010 = {
  july: observe(
    "uber.offer",
    "In July 2010 UberCab offers private cars in San Francisco for 1.5–2 times a taxi fare",
    offer,
  ),
  september: observe("uber.busy", "UberCab reports difficulty covering busy nights", nights),
  october: observe("uber.week", "Uber reports record trips and some customers seeing no cars", record),
};

const premium = rule(
  "uber.premium",
  "There is a case for a premium pickup service",
  "An expensive offer has real usage",
  ["uber.offer", "uber.week"],
);
const everyday = decide(
  "uber.everyday",
  "Test a business built on frequent, ordinary rides",
  "A lower fare and evidence of everyday use warrant testing repeat demand",
  ["uber.lower", "uber.uses"],
);
const density = decide(
  "uber.density",
  "Test whether a denser network can sustain lower fares",
  "Shorter pickups and more paid time give us a mechanism to test",
  ["uber.pickup", "uber.paid", "uber.fare"],
);
const wider = decide(
  "uber.market",
  "Include trips beyond taxi substitution in the market model",
  "Everyday use, a way to serve it and evidence of other travel choices",
  ["uber.everyday", "uber.density", "uber.alternatives"],
);

export const uber = {
  slug: "uber",
  year: "2010–19",
  topic: "Investing",
  method: "preview_edits",
  question: "What are we really investing in?",
  lesson:
    "Start with a black car in San Francisco. Decide what you’d count in the market at each meeting, using only the reports you’ve seen.",
  title: "How big could Uber get?",
  summary:
    "It’s July 2010. UberCab offers a ride across San Francisco for up to twice the price of a taxi. You’re deciding whether to invest.",
  steps: [
    {
      date: "July 2010",
      title: "Who would pay double?",
      text:
        "[TechCrunch](" +
        offer +
        ") describes a private car you can order by iPhone or text. The fare can run to twice the price of a taxi. UberCab says drivers see these pickups as extra income alongside their airport bookings.",
      ask: "Keep the offer. What would we have to believe about the drivers?",
      answer:
        "Their free hours would have to overlap with the hours when riders most need a reliable pickup. We have the price. We haven’t seen a single night of bookings.",
      calls: [save(...reports2010.july), read("uber.offer")],
      next: "Read the first operating update",
    },
    {
      date: "October 2010",
      title: "A record week. Zero cars.",
      text:
        "In September, [UberCab said](" +
        nights +
        ") it could barely cover Thursday through Saturday nights. Now [the company reports](" +
        record +
        ") records for trips, sign-ups and cars on the road. Some customers opened the app and saw no cars at all.",
      ask: "What would the completed-trip chart miss?",
      answer:
        "Everyone who looked, saw no cars and gave up. Ask for the last four Fridays in half-hour intervals. Compare searches, available cars, requests and pickups. Separate first rides on credit from people coming back at full fare.",
      calls: [
        save(...reports2010.september, ...reports2010.october, ...premium),
        read("uber.premium"),
      ],
      next: "Open the new price sheet",
    },
    {
      date: "January 2013",
      title: "What about Tuesday morning?",
      text:
        "[Uber opens uberX to everyone in San Francisco](" +
        low +
        "). Smaller cars, lower prices. The company says customers who booked black cars for business and nights out also used the cheaper option for everyday trips.",
      ask: "I built my model around the occasional expensive ride. What would you change?",
      answer:
        "Add a second line for rides per customer per month. A weekly errand can be worth more over a year than a handful of airport runs. We need repeat usage and the cost of serving those trips.",
      calls: [
        save(
          ...observe("uber.lower", "Uber offers a lower-priced service in San Francisco", low),
          ...observe("uber.uses", "Uber reports customers using uberX for everyday trips", low),
          ...everyday,
        ),
        read("uber.everyday"),
      ],
      next: "Look at a driver’s hour",
    },
    {
      date: "October 2014",
      title: "Where does the extra time come from?",
      text:
        "[Uber’s New York team](" +
        ny +
        ") compares three Septembers. From 2012 to 2014, average pickup time fell from 6.6 to 3.8 minutes. Drivers went from carrying a rider for about a quarter of each hour to nearly half. Fares fell 20% in the final year.",
      ask: "Compare this with San Francisco. What could make a lower fare work for drivers?",
      answer:
        "More everyday trips could leave drivers spending less time between fares. We need to see both effects in the same city. Now look at your market estimate. If it starts with annual taxi fares, which trips are you counting?",
      calls: [
        save(
          ...observe(
            "uber.pickup",
            "Uber reports average New York uberX pickup times of 6.6 minutes in September 2012 and 3.8 minutes in September 2014",
            ny,
          ),
          ...observe(
            "uber.fare",
            "Uber reports a 20% cut in New York uberX fares between September 2013 and September 2014",
            ny,
          ),
          ...observe(
            "uber.paid",
            "Uber reports New York uberX drivers carried passengers for about a quarter of each hour in September 2012 and nearly half in September 2014",
            ny,
          ),
        ),
        call("list_claims", {}),
        read("uber.uses"),
        read("uber.pickup"),
        read("uber.paid"),
        preview(...density),
        save(...density),
      ],
      next: "Open the rider survey",
    },
    {
      date: "November 2014",
      title: "What would you have done without the app?",
      text:
        "[Berkeley researchers](" +
        survey +
        ") asked riders in three San Francisco neighborhoods. Of those who would still have traveled, 39% said taxi and 33% said bus or rail. And 8% of respondents said they would have skipped the trip altogether.",
      ask: "Before I change the model, show me what this adds to the case.",
      answer:
        "Your taxi estimate leaves out both the bus rider and the person who would have stayed home. Model those trips separately. This survey covers several services and mostly evening trips in busy areas. Use it to identify trip types. Estimate their share separately in each city.",
      calls: [
        save(
          ...observe(
            "uber.alternatives",
            "San Francisco survey, three neighborhoods. 8% would skip the trip. Of those still traveling, 39% would use a taxi and 33% public transit",
            survey,
          ),
        ),
        call("list_claims", {}),
        read("uber.everyday"),
        read("uber.density"),
        preview(...wider),
      ],
      next: "Save the thesis and open the filing",
    },
    {
      date: "April 2019",
      title: "The black car was one use of the network.",
      text:
        "In [its IPO filing](" +
        filing +
        "), Uber reports $41.5 billion in ridesharing gross bookings for 2018, up from $18.8 billion in 2016. Those figures measure the value of bookings across markets. Uber’s own revenue is a different number.",
      ask: "Which of our original conclusions did the broader case replace?",
      answer:
        "None. The premium service still has a case. We added a second way to size the business, built on frequency, driver time and trips outside the taxi market. The filing tells us how large it became. We can still recover what justified the idea in 2014.",
      calls: [
        save(...wider),
        save(
          ...observe(
            "uber.bookings",
            "Uber’s April 2019 filing reports $18.8 billion in ridesharing gross bookings for 2016 and $41.5 billion for 2018",
            filing,
          ),
        ),
        read("uber.market"),
        call("explain", { claim: "uber.premium", revision: 8 }),
        call("what_if_withdraw", { claim: "uber.market", reasons: ["uber.alternatives.source"] }),
        read("uber.premium"),
      ],
    },
  ],
};
