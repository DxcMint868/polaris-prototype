import { LoggerService } from "@nestjs/common";
import * as fs from "fs";

export class FileLogger implements LoggerService {
  log(message: string) {
    fs.appendFileSync("app.log", `[LOG] ${message}\n`);
  }
  error(message: string, trace?: string) {
    fs.appendFileSync("app.log", `[ERROR] ${message} ${trace || ""}\n`);
  }
  warn(message: string) {
    fs.appendFileSync("app.log", `[WARN] ${message}\n`);
  }
}
