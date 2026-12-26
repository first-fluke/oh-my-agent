import { openDatabase } from "./db.js";
import { addMember } from "./members.js";

const [name, email, phone, password] = process.argv.slice(2);
if (!password) {
  console.error('Usage: npm run add-member -- "<name>" <e-mail> "<phone>" "<password>"');
  process.exit(1);
}
addMember(openDatabase(process.env.DATABASE_FILE ?? "club.db"), {
  name,
  email,
  phone,
  password,
});
