import { NestFactory } from "@nestjs/core";
import { AppModule } from "./app.module";
import { FileLogger } from "./file-logger/file-logger.service";

async function bootstrap() {
  const fileLogger = new FileLogger();
  const app = await NestFactory.create(AppModule, { logger: fileLogger });

  app.enableCors();

  const port = process.env["PORT"] || 3000;
  await app.listen(port);

  fileLogger.log(`✌️ Quote Engine running on http://localhost:${port}`);
}

bootstrap();
