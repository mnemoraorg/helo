export type Environment = Readonly<Record<string, string | undefined>>;

export type ApplicationConfig = {
  environment: "development" | "staging" | "production";
  port: number;
};

export type BetterAuthConfig = {
  cookieDomain: string | undefined;
  secret: string;
  url: string;
};

export type CorsConfig = {
  allowedHeaders: string[];
  allowedMethods: string[];
  allowedOrigins: string[];
  allowCredentials: boolean;
  exposedHeaders: string[];
};

export type DatabaseConfig = {
  url: string;
};

export type InternalConfig = {
  serviceSecret: string | undefined;
};

export type GoogleConfig = {
  clientId: string;
  clientSecret: string;
};
